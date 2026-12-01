use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::drive::{self, Computed, Job, Stops, Target};
use super::lock::{self, Row, Standing};
use super::tier::Caps;
use super::{
    Ask, CONTENTION, DOC_SUFFIX, Finding, Inputs, LAWS_HALF, LOCK_SUFFIX, Lint, Mode, RED, REFUSED,
    RUNNER_FAILED, SHARED_HALF, Source, UNMEASURED, compile, display_path, emit, is_shared_half,
    lints_json, opened_documents, stem_atom, write_modules,
};
use super::{commit, measured, price, report, shard};
use crate::alloy_jvm::adapter::{Adapter, Machine, Refusal, Warning, human};
use crate::alloy_jvm::{self, Jvm};
use crate::json::Json;

type Fields = Vec<(String, Json)>;

/// A solving pass's first and last progress lines. The last is said on drop, so every exit path
/// says how long the pass ran, refusals and runner failures included. Inside `_span`, so both
/// name the document.
struct PassLog {
    solving: bool,
    counts: Option<String>,
    _span: tracing::span::EnteredSpan,
}

impl PassLog {
    fn begin(stem: &str, ask: &Ask) -> Self {
        let mode = match &ask.mode {
            Mode::Check => Some("check".to_owned()),
            Mode::Write if ask.checked => Some("check and write".to_owned()),
            Mode::Write => Some("write".to_owned()),
            Mode::Shard(s) => Some(format!("shard {} of {}", s.index, s.count)),
            Mode::Price(asked) => Some(format!("price of {}", asked.command)),
            Mode::Compile | Mode::Parse | Mode::Staged => None,
        };
        let span = tracing::info_span!("assay", stem = %stem).entered();
        if let Some(mode) = &mode {
            tracing::info!("{mode} at the {} tier, begins", ask.tier.name());
        }
        Self {
            solving: mode.is_some(),
            counts: None,
            _span: span,
        }
    }
}

impl Drop for PassLog {
    fn drop(&mut self) {
        if self.solving {
            let counts = self
                .counts
                .take()
                .unwrap_or_else(|| "no rows answered".to_owned());
            // `_span` is still entered: fields drop after this body runs.
            tracing::info!("ended, {counts}");
        }
    }
}

/// Where one document's report goes: stdout for the sub-second modes, `--json`'s sink for a
/// solving pass, whose stdout gets the summary instead.
struct Reporter<'a> {
    ask: &'a Ask,
    stem: String,
    began: Instant,
    changes: Vec<String>,
}

impl Reporter<'_> {
    fn emit(&self, fields: Fields, code: u8) -> u8 {
        let text = Json::Obj(fields).render();
        if matches!(self.ask.mode, Mode::Check | Mode::Write) {
            let ctx = report::Context {
                stem: &self.stem,
                tier: self.ask.tier.name(),
                wall: self.began.elapsed(),
                changes: &self.changes,
            };
            report::deliver(&text, &self.ask.report, &ctx);
        } else {
            print!("{text}");
        }
        code
    }
}

fn dir_of(spec: &Path) -> &Path {
    spec.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

type Opened = BTreeMap<String, (String, String)>;

fn opened(spec: &Path, doc: &str, read: &dyn Fn(&Path) -> Option<String>) -> Opened {
    let beside: Vec<String> = std::fs::read_dir(dir_of(spec))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(DOC_SUFFIX) && !is_shared_half(n))
        .collect();
    let mut found = Opened::new();
    let mut todo = opened_documents(doc);
    while let Some(atom) = todo.pop() {
        if found.contains_key(&atom) {
            continue;
        }
        let mut named = beside.iter().filter(|n| stem_atom(n) == atom);
        let (Some(name), None) = (named.next(), named.next()) else {
            continue;
        };
        let Some(text) = read(&dir_of(spec).join(name)) else {
            continue;
        };
        todo.extend(opened_documents(&text));
        found.insert(atom, (name.clone(), text));
    }
    found
}

fn locked_inputs<'a>(doc_name: &'a str, opened: &'a Opened) -> Vec<&'a str> {
    [doc_name, SHARED_HALF, LAWS_HALF]
        .into_iter()
        .chain(opened.values().map(|(name, _)| name.as_str()))
        .collect()
}

/// The `HEAD` a solving pass answers for. `--write` refuses, before any solve, while the text it
/// would lock differs from that commit, so a lock never records verdicts about text no commit has.
/// A shard refuses as `--write` does, since what it measures is bound for a lock, and so does a
/// price, whose every row names the commit it measured.
fn measured_against(spec: &Path, inputs: &[&str], ask: &Ask) -> Result<Option<String>, ()> {
    let dir = dir_of(spec);
    let refusing = match ask.mode {
        Mode::Shard(_) => "--shard measures",
        Mode::Price(_) => "--price measures",
        _ => "--write locks",
    };
    match ask.mode {
        Mode::Check => Ok(commit::head(dir)),
        Mode::Write | Mode::Shard(_) | Mode::Price(_) => match commit::dirty_inputs(dir, inputs) {
            Ok(dirty) if dirty.is_empty() => Ok(commit::head(dir)),
            Ok(dirty) => {
                eprintln!(
                    "assay: {refusing} committed text only; uncommitted: {}",
                    dirty.join(", ")
                );
                Err(())
            }
            Err(why) => {
                eprintln!("assay: {refusing} committed text only; {why}");
                Err(())
            }
        },
        Mode::Compile | Mode::Parse | Mode::Staged => Ok(None),
    }
}

fn staged(path: &Path) -> Option<String> {
    let rel = display_path(path);
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(dorc_testbed::repo_root())
        .arg("show")
        .arg(format!(":{rel}"))
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

#[expect(
    clippy::too_many_lines,
    reason = "one document's pass, in the order the modes branch"
)]
pub(super) fn one(spec: &Path, out: Option<PathBuf>, ask: &Ask) -> u8 {
    let began = Instant::now();
    let read = |path: &Path| {
        if ask.mode == Mode::Staged {
            staged(path)
        } else {
            std::fs::read_to_string(path).ok()
        }
    };
    let Some(doc) = read(spec) else {
        eprintln!("assay: {}: unreadable", spec.display());
        return REFUSED;
    };
    let mut texts = [
        Some(doc),
        read(&spec.with_file_name(SHARED_HALF)),
        read(&spec.with_file_name(LAWS_HALF)),
    ];
    let written = match &ask.mode {
        Mode::Price(asked) => match price::rescope(&mut texts, asked) {
            Ok(written) => written,
            Err(why) => {
                eprintln!("assay: {}: {} {why}", display_path(spec), asked.command);
                return REFUSED;
            }
        },
        _ => None,
    };
    let [doc, shared, laws] = texts;
    let doc = doc.unwrap_or_default();
    let lossy = |s: Option<&std::ffi::OsStr>| {
        s.map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let doc_name = lossy(spec.file_name());
    let stem = doc_name
        .strip_suffix(DOC_SUFFIX)
        .map_or_else(|| lossy(spec.file_stem()), str::to_owned);
    let opened = opened(spec, &doc, &read);
    let Ok(commit) = measured_against(spec, &locked_inputs(&doc_name, &opened), ask) else {
        return REFUSED;
    };
    let mut reporter = Reporter {
        ask,
        stem: stem.clone(),
        began,
        changes: Vec::new(),
    };
    let out = out.unwrap_or_else(|| {
        // A price's modules and the instances its solves store stay where no other pass looks.
        let dir = match ask.mode {
            Mode::Staged => format!("{stem}.staged"),
            Mode::Price(_) => format!("{stem}.price"),
            _ => stem.clone(),
        };
        internal_tooling::target_dir().join("alloy").join(dir)
    });
    let spec_path = display_path(spec);
    let siblings: BTreeMap<String, Source<'_>> = opened
        .iter()
        .map(|(atom, (name, text))| (atom.clone(), Source { name, text }))
        .collect();
    let inputs = Inputs {
        siblings: &siblings,
        doc: Source {
            name: &doc_name,
            text: &doc,
        },
        shared: shared.as_deref().map(|text| Source {
            name: SHARED_HALF,
            text,
        }),
        laws: laws.as_deref().map(|text| Source {
            name: LAWS_HALF,
            text,
        }),
    };
    let mut fields: Fields = vec![
        ("spec".to_owned(), Json::str(&spec_path)),
        ("out".to_owned(), Json::str(out.display().to_string())),
    ];
    if matches!(ask.mode, Mode::Check | Mode::Write) {
        fields.push((
            "commit".to_owned(),
            commit.as_deref().map_or(Json::Null, Json::str),
        ));
    }
    let compiled = match compile(&inputs) {
        Ok(compiled) => compiled,
        Err(findings) => {
            fields.push(("modules".to_owned(), Json::Arr(Vec::new())));
            fields.push(("lints".to_owned(), lints_json(&findings)));
            return reporter.emit(fields, REFUSED);
        }
    };
    match write_modules(&out, &compiled.modules) {
        Ok(paths) => fields.push((
            "modules".to_owned(),
            Json::Arr(paths.into_iter().map(Json::Str).collect()),
        )),
        Err(e) => {
            eprintln!("assay: writing {}: {e}", out.display());
            return RED;
        }
    }
    fields.extend(
        compiled
            .report
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.clone())),
    );
    if ask.mode == Mode::Compile {
        return reporter.emit(fields, 0);
    }
    let mut log = PassLog::begin(&stem, ask);
    let jvm = match Jvm::from_env() {
        Ok(jvm) => jvm,
        Err(why) => return reporter.emit(runner_failed(fields, &why), RUNNER_FAILED),
    };
    let lock_path = spec.with_file_name(format!("{stem}{LOCK_SUFFIX}"));
    let committed_text = match ask.mode {
        Mode::Staged => staged(&lock_path),
        Mode::Price(_) => None,
        _ => std::fs::read_to_string(&lock_path).ok(),
    };
    let committed = match committed_text.as_deref().map(lock::parse) {
        None => Vec::new(),
        Some(Some(rows)) => rows,
        Some(None) => {
            fields.push((
                "lock".to_owned(),
                Json::obj([
                    ("path", Json::str(display_path(&lock_path))),
                    ("status", Json::str("unreadable")),
                ]),
            ));
            return reporter.emit(fields, RED);
        }
    };
    let measured_path = spec.with_file_name(format!("{stem}{}", measured::SUFFIX));
    let measured_before = match ask.mode {
        Mode::Price(_) => Vec::new(),
        _ => std::fs::read_to_string(&measured_path)
            .map(|t| measured::parse(&t))
            .unwrap_or_default(),
    };
    let caps = match ask.mode {
        Mode::Price(_) => price::caps(&ask.caps),
        _ => super::tier::with_overrides(ask.tier.caps(), &ask.caps),
    };
    let mut caps = match caps {
        Ok(caps) => caps,
        Err(why) => {
            eprintln!("assay: {why}");
            return REFUSED;
        }
    };
    let target = match resolve_target(&ask.target, &compiled.modules) {
        Ok(t) => t,
        Err(why) => {
            eprintln!("assay: {why}");
            return REFUSED;
        }
    };

    if matches!(ask.mode, Mode::Parse | Mode::Staged) {
        caps.machine = Machine {
            heap_mb: caps.machine.heap_mb.min(1024),
            procs: caps.machine.procs,
        };
        let job = Job {
            out: &out,
            modules: &compiled.modules,
            conjunctions: &compiled.conjunctions,
            committed: &committed,
            measured: &measured_before,
            tier: ask.tier,
            caps,
            target: &target,
            stem: &stem,
            solver_build: jvm.solver_build(),
            share: None,
            began: ask.began,
        };
        let mut adapter = match Adapter::new(&jvm, caps.machine) {
            Ok(a) => a,
            Err(why) => return reporter.emit(runner_failed(fields, &why), RUNNER_FAILED),
        };
        let stops = if ask.mode == Mode::Parse {
            let mut stops = Stops::default();
            for (name, _) in &compiled.modules {
                match adapter.parse_only(&out.join(name), &[]) {
                    Ok((_, warnings)) => stops
                        .warnings
                        .extend(warnings.into_iter().map(|w| (name.clone(), w))),
                    Err(r) => stops.refusals.push((name.clone(), r)),
                }
            }
            stops
        } else {
            match drive::survey(&mut adapter, &job) {
                Ok(survey) => {
                    if survey.stops.refusals.is_empty() {
                        fields.push((
                            "key_diff".to_owned(),
                            key_diff(&survey.entries, &committed, &spec_path),
                        ));
                    }
                    survey.stops
                }
                Err(why) => return reporter.emit(runner_failed(fields, &why), RUNNER_FAILED),
            }
        };
        if stops.is_empty() {
            return reporter.emit(fields, 0);
        }
        set(
            &mut fields,
            "lints",
            lints_json(&stopped(&stops, &compiled.modules, &doc_name, &out)),
        );
        return reporter.emit(fields, REFUSED);
    }

    let share = match ask.mode {
        Mode::Shard(share) => Some(share),
        _ => None,
    };
    let job = Job {
        out: &out,
        modules: &compiled.modules,
        conjunctions: &compiled.conjunctions,
        committed: &committed,
        measured: &measured_before,
        tier: ask.tier,
        caps,
        target: &target,
        stem: &stem,
        solver_build: jvm.solver_build(),
        share,
        began: ask.began,
    };
    let ran = if ask.merge {
        // The merge only parses, to recompute the plan and the keys; the parse lint's heap does.
        let mut parsing = job;
        parsing.caps.machine.heap_mb = caps.machine.heap_mb.min(1024);
        match shard::merged(&jvm, &parsing, commit.as_deref(), &ask.partials) {
            Ok(ran) => ran,
            Err(shard::Refusal::Runner(why)) => {
                return reporter.emit(runner_failed(fields, &why), RUNNER_FAILED);
            }
            Err(shard::Refusal::Gap(problems)) => {
                for problem in &problems {
                    eprintln!("assay: {problem}");
                }
                fields.push((
                    "merge".to_owned(),
                    Json::Arr(problems.into_iter().map(Json::Str).collect()),
                ));
                return reporter.emit(fields, REFUSED);
            }
        }
    } else {
        if !crate::preflight::gate(
            "alloy",
            Some(crate::preflight::jvm_ram(caps.machine.heap_mb)),
        ) {
            return reporter.emit(runner_failed(fields, "preflight refused"), RUNNER_FAILED);
        }
        let _hold = match crate::exclusive::hold("assay") {
            Ok(hold) => hold,
            Err(code) => {
                let code = if code == CONTENTION {
                    CONTENTION
                } else {
                    RUNNER_FAILED
                };
                return reporter.emit(runner_failed(fields, "the heavy-work lock"), code);
            }
        };
        let jvm = match jvm.with_built_glucose() {
            Ok(jvm) => jvm,
            Err(why) => return reporter.emit(runner_failed(fields, &why), RUNNER_FAILED),
        };
        let job = Job {
            solver_build: jvm.solver_build(),
            ..job
        };
        match drive::run(&jvm, &job) {
            Ok(ran) => ran,
            Err(why) => return reporter.emit(runner_failed(fields, &why), RUNNER_FAILED),
        }
    };
    log.counts = Some(drive::row_counts(&ran.rows));
    if !ran.stops.is_empty() {
        set(
            &mut fields,
            "lints",
            lints_json(&stopped(&ran.stops, &compiled.modules, &doc_name, &out)),
        );
        return reporter.emit(fields, REFUSED);
    }
    if let Some(share) = share {
        return partial(ran, share, &stem, commit, caps, &ask.partials, began);
    }
    if let Mode::Price(asked) = &ask.mode {
        return price::record(&price::Priced {
            spec: spec_path,
            asked: asked.clone(),
            written,
            commit: commit.unwrap_or_default(),
            caps,
            rows: ran.rows,
        });
    }
    let rows = ran.rows;
    let judged: Vec<(Standing, Option<&Row>)> = rows
        .iter()
        .map(|c| {
            let prior = committed
                .iter()
                .find(|r| r.module == c.row.module && r.name == c.row.name);
            (lock::judge(prior, &c.row), prior)
        })
        .collect();
    let gone: Vec<&Row> = if target == Target::All {
        committed
            .iter()
            .filter(|r| {
                !rows
                    .iter()
                    .any(|c| c.row.module == r.module && c.row.name == r.name)
            })
            .collect()
    } else {
        Vec::new()
    };
    fields.push((
        "commands".to_owned(),
        Json::Arr(
            rows.iter()
                .zip(&judged)
                .map(|(c, (s, _))| command_json(c, *s, &rows))
                .collect(),
        ),
    ));
    let mismatched = judged
        .iter()
        .any(|(s, _)| matches!(s, Standing::Mismatch(_)))
        || !gone.is_empty();
    let unmeasured = judged
        .iter()
        .any(|(s, _)| matches!(s, Standing::Unmeasured | Standing::Owed));
    let mut summary: Fields = vec![
        ("path".to_owned(), Json::str(display_path(&lock_path))),
        ("tier".to_owned(), Json::str(ask.tier.name())),
    ];
    for (heading, standings) in [
        (
            "mismatches",
            &[
                Standing::Mismatch(lock::Why::New),
                Standing::Mismatch(lock::Why::Moved),
            ][..],
        ),
        ("unmeasured", &[Standing::Unmeasured][..]),
        ("owed", &[Standing::Owed][..]),
        ("deferred", &[Standing::Deferred][..]),
        ("accepted_reds", &[Standing::AcceptedRed][..]),
        ("accepted_unmeasured", &[Standing::AcceptedUnmeasured][..]),
        ("accepted_errors", &[Standing::AcceptedError][..]),
        ("carried", &[Standing::Carried][..]),
    ] {
        let listed: Vec<Json> = rows
            .iter()
            .zip(&judged)
            .filter(|(_, (s, _))| standings.contains(s))
            .map(|(c, _)| Json::str(format!("{}.{}", c.row.module, c.row.name)))
            .collect();
        summary.push((heading.to_owned(), Json::Arr(listed)));
    }
    summary.push((
        "gone".to_owned(),
        Json::Arr(
            gone.iter()
                .map(|r| Json::str(format!("{}.{}", r.module, r.name)))
                .collect(),
        ),
    ));
    let computed: Vec<Row> = rows.iter().map(|c| c.row.clone()).collect();
    let (verdict, verdict_code) = match (committed_text.is_some(), mismatched, unmeasured) {
        (false, _, _) => ("missing", RED),
        (true, true, _) => ("mismatch", RED),
        (true, false, true) => ("unmeasured", UNMEASURED),
        (true, false, false) => ("matches", 0),
    };
    let code = if ask.mode == Mode::Write {
        let next = lock::next(
            &committed,
            &computed,
            ask.tier == super::tier::Tier::Official,
        );
        reporter.changes = lock_changes(&committed, &next);
        let written = std::fs::write(&lock_path, lock::render(&next, commit.as_deref()))
            .map_err(|e| (lock_path.clone(), e))
            .and_then(|()| {
                if ask.tier != super::tier::Tier::Official {
                    return Ok(());
                }
                let built = measured::Header {
                    commit: commit.clone(),
                    jar: alloy_jvm::jar_digest().ok(),
                    adapter: alloy_jvm::adapter_digest().ok(),
                    solver: drive::SOLVER.to_owned(),
                };
                let records = measured::next(&measured_before, &rows, &next);
                std::fs::write(&measured_path, measured::render(&built, &records))
                    .map_err(|e| (measured_path.clone(), e))
            });
        match written {
            Ok(()) => {
                summary.push(("status".to_owned(), Json::str("written")));
                if ask.checked {
                    summary.push(("verdict".to_owned(), Json::str(verdict)));
                    verdict_code
                } else {
                    0
                }
            }
            Err((path, e)) => {
                eprintln!("assay: writing {}: {e}", path.display());
                summary.push(("status".to_owned(), Json::str("unwritten")));
                RED
            }
        }
    } else {
        summary.push(("status".to_owned(), Json::str(verdict)));
        verdict_code
    };
    let disagreeing = if ask.tier == super::tier::Tier::Official {
        disagreements(&rows, &compiled.conjunctions)
    } else {
        Vec::new()
    };
    let code = if disagreeing.is_empty() { code } else { RED };
    summary.push((
        "construction_disagreements".to_owned(),
        Json::Arr(disagreeing.into_iter().map(Json::Str).collect()),
    ));
    fields.push(("lock".to_owned(), Json::Obj(summary)));
    reporter.emit(fields, code)
}

/// A shard's last act: its rows, as measured, into a partial. Judging and the lock are the merge's.
fn partial(
    ran: drive::Ran,
    share: shard::Share,
    stem: &str,
    commit: Option<String>,
    caps: Caps,
    dir: &Path,
    began: Instant,
) -> u8 {
    let digests = alloy_jvm::jar_digest().and_then(|jar| Ok((jar, alloy_jvm::adapter_digest()?)));
    let (jar, adapter) = match digests {
        Ok(digests) => digests,
        Err(why) => {
            eprintln!("assay: {why}");
            return RUNNER_FAILED;
        }
    };
    let drive::Ran {
        rows,
        plan,
        options,
        ..
    } = ran;
    let header = shard::Header {
        stem: stem.to_owned(),
        commit: commit.unwrap_or_default(),
        share,
        plan: plan.map(|p| p.digest).unwrap_or_default(),
        jar,
        adapter,
        options,
        caps,
    };
    match shard::write(dir, &header, &rows) {
        Ok(path) => {
            println!(
                "{stem}: official tier, shard {} of {}, {} rows in {}",
                share.index,
                share.count,
                rows.len(),
                human(began.elapsed())
            );
            println!("commit: {}", header.commit);
            println!("rows: {}", drive::row_counts(&rows));
            println!("partial: {}", path.display());
            0
        }
        Err(e) => {
            eprintln!("assay: writing a partial under {}: {e}", dir.display());
            RUNNER_FAILED
        }
    }
}

pub(super) fn disagreements(
    rows: &[Computed],
    conjunctions: &[(String, Vec<String>)],
) -> Vec<String> {
    let result = |module: &str, name: &str| {
        rows.iter()
            .find(|c| c.row.module == module && c.row.name == name)
            .map(|c| c.row.result)
    };
    conjunctions
        .iter()
        .filter(|(module, members)| {
            let Some(every) = result(module, super::book::EVERY_SITE).filter(|o| o.definite())
            else {
                return false;
            };
            let lines: Vec<lock::Outcome> = members
                .iter()
                .filter_map(|m| result(module, m))
                .filter(|o| o.definite())
                .collect();
            lines.len() == members.len()
                && (every == lock::Outcome::NoCounterexample)
                    != lines.iter().all(|o| *o == lock::Outcome::NoCounterexample)
        })
        .map(|(module, _)| module.clone())
        .collect()
}

fn resolve_target(target: &Target, modules: &[(String, emit::Rendered)]) -> Result<Target, String> {
    let Target::Only { module, label } = target else {
        return Ok(target.clone());
    };
    let holders: Vec<String> = modules
        .iter()
        .map(|(n, r)| (n.trim_end_matches(super::MODULE_SUFFIX), r))
        .filter(|(n, _)| module.is_empty() || n == module)
        .filter(|(_, r)| {
            super::alloy::items(&r.text, 1).iter().any(
                |i| matches!(i.head(), super::Head::Command { name: Some(n), .. } if n == *label),
            )
        })
        .map(|(n, _)| n.to_owned())
        .collect();
    match holders.as_slice() {
        [one] => Ok(Target::Only {
            module: one.clone(),
            label: label.clone(),
        }),
        [] if module.is_empty() => Err(format!("{label} names no command")),
        [] => Err(format!("{module}.{label} names no command")),
        many => Err(format!(
            "{label} is ambiguous; name one of {}",
            many.iter()
                .map(|m| format!("{m}.{label}"))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

fn premise(c: &Computed, rows: &[Computed]) -> Option<String> {
    if c.row.kind != "check" {
        return None;
    }
    let find = |name: &str| {
        rows.iter()
            .find(|r| r.row.module == c.row.module && r.row.name == name)
            .map(|r| r.row.result.name().to_owned())
    };
    let book = c.row.module.strip_prefix("book_");
    Some(
        find(&format!("{}_premise", c.row.name))
            .or_else(|| book.and_then(find))
            .or_else(|| book.and_then(|_| find(&c.row.module)))
            .unwrap_or_else(|| "absent".to_owned()),
    )
}

fn command_json(c: &Computed, standing: Standing, rows: &[Computed]) -> Json {
    let mut json = c.row.json();
    if let Json::Obj(fields) = &mut json {
        if let Some(e) = c.expects {
            fields.push(("expect".to_owned(), Json::Num(e)));
        }
        if let Some(p) = premise(c, rows) {
            fields.push(("premise".to_owned(), Json::str(p)));
        }
        let ms = |n: Option<u64>| n.map_or(Json::Null, Json::Num);
        fields.push(("platform".to_owned(), Json::str(&c.platform)));
        fields.push(("solver_build".to_owned(), Json::str(&c.solver_build)));
        fields.push(("provenance".to_owned(), Json::str(c.provenance.name())));
        fields.push(("standing".to_owned(), Json::str(standing.name())));
        fields.push(("wall_ms".to_owned(), ms(c.wall_ms)));
        fields.push(("translation_ms".to_owned(), ms(c.translation_ms)));
        fields.push(("search_ms".to_owned(), ms(c.search_ms)));
        if let Some(note) = &c.note {
            fields.push(("note".to_owned(), Json::str(note)));
        }
    }
    json
}

fn key_diff(entries: &[drive::Entry], committed: &[Row], spec: &str) -> Json {
    let moved: Vec<String> = entries
        .iter()
        .filter(|e| {
            committed
                .iter()
                .find(|r| r.module == e.module && r.name == e.info.label)
                .is_none_or(|r| !(r.result.definite() && r.key.is_some() && r.key == e.key))
        })
        .map(|e| format!("{}.{}", e.module, e.info.label))
        .collect();
    if !moved.is_empty() {
        eprintln!(
            "assay: {} rows of {spec} go unmeasured with this commit (their keys moved from the lock's): {}",
            moved.len(),
            moved.join(", ")
        );
    }
    Json::Arr(moved.into_iter().map(Json::Str).collect())
}

/// The rows a write changes: `+` new, `~` moved, `-` gone.
fn lock_changes(before: &[Row], after: &[Row]) -> Vec<String> {
    let id = |r: &Row| format!("{}.{}", r.module, r.name);
    let mut changes: Vec<String> = after
        .iter()
        .filter_map(|r| {
            match before
                .iter()
                .find(|b| b.module == r.module && b.name == r.name)
            {
                None => Some(format!("+ {} {}", id(r), r.result.name())),
                Some(b) if b.result != r.result => Some(format!(
                    "~ {} {} -> {}",
                    id(r),
                    b.result.name(),
                    r.result.name()
                )),
                Some(_) => None,
            }
        })
        .collect();
    changes.extend(
        before
            .iter()
            .filter(|b| {
                !after
                    .iter()
                    .any(|r| r.module == b.module && r.name == b.name)
            })
            .map(|b| format!("- {} {}", id(b), b.result.name())),
    );
    changes
}

fn stopped(
    stops: &Stops,
    modules: &[(String, emit::Rendered)],
    doc_name: &str,
    out: &Path,
) -> Vec<Finding> {
    let mut findings = unparsed(&stops.refusals, modules, doc_name, out);
    findings.extend(warned(&stops.warnings, modules, doc_name, out));
    findings
}

/// The spec line a position Alloy reports in a generated module walks back to.
fn origin(
    file: Option<&str>,
    line: Option<u64>,
    column: Option<u64>,
    modules: &[(String, emit::Rendered)],
) -> Option<(String, usize)> {
    let name = file?.rsplit(['/', '\\']).next()?;
    let (_, rendered) = modules.iter().find(|(n, _)| n == name)?;
    let line = usize::try_from(line?).ok()?;
    let column = usize::try_from(column.unwrap_or(1)).ok()?;
    rendered
        .origin(line, column)
        .map(|s| (s.file.clone(), s.line))
}

/// One finding per warning. Every root that opens the module a warning sits in reports it again,
/// so the position Alloy gives, not the root, is what makes two warnings one.
fn warned(
    warnings: &[(String, Warning)],
    modules: &[(String, emit::Rendered)],
    doc_name: &str,
    out: &Path,
) -> Vec<Finding> {
    let mut unique = BTreeMap::new();
    for (root, w) in warnings {
        let at = w
            .file
            .as_deref()
            .and_then(|f| f.rsplit(['/', '\\']).next())
            .unwrap_or(root);
        let (file, line) = origin(w.file.as_deref(), w.line, w.column, modules)
            .unwrap_or_else(|| (doc_name.to_owned(), 0));
        let position = (
            file,
            line,
            at.to_owned(),
            w.line.unwrap_or(0),
            w.column.unwrap_or(0),
        );
        unique
            .entry(position)
            .or_insert_with(|| drive::portable(&w.message, out));
    }
    unique
        .into_iter()
        .map(|((file, line, at, at_line, at_column), message)| {
            Finding::new(Lint::AlloyRaisesNoWarning, &file, line)
                .with("module", format!("{at}:{at_line}:{at_column}"))
                .with("message", message)
        })
        .collect()
}

fn unparsed(
    refusals: &[(String, Refusal)],
    modules: &[(String, emit::Rendered)],
    doc_name: &str,
    out: &Path,
) -> Vec<Finding> {
    type Group = (String, Vec<String>, Option<(String, usize)>);
    let mut grouped: Vec<Group> = Vec::new();
    for (module, r) in refusals {
        let source = origin(r.file.as_deref(), r.line, r.column, modules);
        let message = drive::portable(&r.message, out);
        match grouped.iter_mut().find(|(m, _, _)| *m == message) {
            Some((_, stopped, _)) => stopped.push(module.clone()),
            None => grouped.push((message, vec![module.clone()], source)),
        }
    }
    grouped
        .into_iter()
        .map(|(message, stopped, origin)| {
            let (file, line) = origin.unwrap_or_else(|| (doc_name.to_owned(), 0));
            Finding::new(Lint::AlloyParses, &file, line)
                .with("modules", stopped.join(" "))
                .with("message", message)
        })
        .collect()
}

fn runner_failed(mut fields: Fields, why: &str) -> Fields {
    fields.push(("runner".to_owned(), Json::str(why)));
    fields
}

fn set(fields: &mut [(String, Json)], key: &str, value: Json) {
    if let Some((_, slot)) = fields.iter_mut().find(|(k, _)| k == key) {
        *slot = value;
    }
}

#[cfg(test)]
mod tests {
    use super::premise;
    use crate::assay::drive::{Computed, Provenance, Target};
    use crate::assay::lock::Outcome;
    use crate::assay::lock::Row;

    fn computed(module: &str, name: &str, kind: &str, result: Outcome) -> Computed {
        Computed {
            row: Row {
                module: module.to_owned(),
                name: name.to_owned(),
                kind: kind.to_owned(),
                scope: String::new(),
                result,
                phase: None,
                budget: None,
                heap: None,
                size: None,
                key: None,
                message: None,
            },
            provenance: Provenance::Fresh,
            wall_ms: None,
            translation_ms: None,
            search_ms: None,
            note: None,
            index: 0,
            expects: None,
            platform: "linux".to_owned(),
            solver_build: "jar-bundled".to_owned(),
        }
    }

    #[test]
    fn a_conjunction_disagreeing_with_its_individually_solved_lines_is_found() {
        let conj = vec![(
            "book_b".to_owned(),
            vec!["site_1".to_owned(), "site_2".to_owned()],
        )];
        let rows = |every: Outcome, second: Outcome| {
            vec![
                computed("book_b", "site_1", "check", Outcome::NoCounterexample),
                computed("book_b", "site_2", "check", second),
                computed("book_b", "every_site", "check", every),
            ]
        };
        let green = Outcome::NoCounterexample;
        assert!(super::disagreements(&rows(green, green), &conj).is_empty());
        assert!(
            super::disagreements(
                &rows(Outcome::Counterexample, Outcome::Counterexample),
                &conj
            )
            .is_empty()
        );
        assert_eq!(
            super::disagreements(&rows(green, Outcome::Counterexample), &conj),
            vec!["book_b"]
        );
        assert_eq!(
            super::disagreements(&rows(Outcome::Counterexample, green), &conj),
            vec!["book_b"]
        );
        assert!(
            super::disagreements(&rows(Outcome::Timeout, Outcome::Counterexample), &conj)
                .is_empty()
        );
    }

    #[test]
    fn a_warning_is_one_finding_per_place_however_many_roots_report_it() {
        // `species.als` is opened by every book, so each book's parse repeats its warnings; one
        // message at two places is still two warnings.
        let species = crate::assay::emit::render(&format!(
            "{o}s.assay.md{o}10\npred p {{ no A no B }}\npred q {{ no A no B }}\n",
            o = crate::assay::emit::ORIGIN
        ))
        .expect("renders");
        let modules = vec![("species.als".to_owned(), species)];
        let at = |line| crate::alloy_jvm::adapter::Warning {
            message: "Implicit in-line conjunction".to_owned(),
            file: Some("/out/species.als".to_owned()),
            line: Some(line),
            column: Some(13),
        };
        let warnings = vec![
            ("book_a.als".to_owned(), at(1)),
            ("book_b.als".to_owned(), at(1)),
            ("laws.als".to_owned(), at(2)),
        ];
        let found = super::warned(
            &warnings,
            &modules,
            "s.assay.md",
            std::path::Path::new("/out"),
        );
        let places: Vec<(&str, usize)> = found.iter().map(|f| (f.file.as_str(), f.line)).collect();
        assert_eq!(places, [("s.assay.md", 10), ("s.assay.md", 11)]);
        assert!(
            found
                .iter()
                .all(|f| f.lint == crate::assay::Lint::AlloyRaisesNoWarning)
        );
    }

    #[test]
    fn a_write_locks_every_document_the_spec_opens_through_any_other() {
        let spec = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("assay_fixture")
            .join("sprockets.assay.md");
        let read = |p: &std::path::Path| std::fs::read_to_string(p).ok();
        let doc = read(&spec).expect("the fixture reads");
        let opened = super::opened(&spec, &doc, &read);
        assert_eq!(
            super::locked_inputs("sprockets.assay.md", &opened),
            [
                "sprockets.assay.md",
                "shared.assay.md",
                "shared-laws.assay.md",
                "gadgets.assay.md",
                "widgets.assay.md"
            ]
        );
    }

    #[test]
    fn a_target_naming_a_command_its_module_does_not_hold_is_refused() {
        // A named module once passed unchecked, and a price of a misspelled command wrote no rows.
        let (_, compiled) = crate::assay::drive::fixture();
        let only = |module: &str, label: &str| Target::Only {
            module: module.to_owned(),
            label: label.to_owned(),
        };
        let law = "everyWobbleIsHeardWhenSpoken";
        assert_eq!(
            super::resolve_target(&only("", law), &compiled.modules),
            Ok(only("laws", law))
        );
        assert_eq!(
            super::resolve_target(&only("laws", law), &compiled.modules),
            Ok(only("laws", law))
        );
        for (module, label) in [
            ("laws", "noSuchLaw"),
            ("book_corpus", law),
            ("", "noSuchLaw"),
        ] {
            assert!(
                super::resolve_target(&only(module, label), &compiled.modules).is_err(),
                "{module}.{label}"
            );
        }
    }

    #[test]
    fn a_premise_is_the_twin_else_the_books_run_else_absent() {
        let rows = vec![
            computed("laws", "k", "check", Outcome::NoCounterexample),
            computed("laws", "k_premise", "run", Outcome::Unsat),
            computed("laws", "lone", "check", Outcome::NoCounterexample),
            computed("book_b", "site_1", "check", Outcome::NoCounterexample),
            computed("book_b", "b", "run", Outcome::Sat),
            computed("book_corpus", "law", "check", Outcome::NoCounterexample),
            computed("book_corpus", "book_corpus", "run", Outcome::Deferred),
        ];
        let got: Vec<Option<String>> = rows.iter().map(|c| premise(c, &rows)).collect();
        let want = [
            Some("unsat"),
            None,
            Some("absent"),
            Some("sat"),
            None,
            Some("deferred"),
            None,
        ];
        assert_eq!(got, want.map(|w| w.map(str::to_owned)));
    }
}
