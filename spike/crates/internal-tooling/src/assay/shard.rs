//! One official pass split across processes on several machines (`notes/30Y` § 3): which commands
//! each shard solves, the partial a shard writes where an unsharded pass would judge and write the
//! lock, and the merge, which refuses any gap and otherwise hands the rows to the same judging and
//! writing an unsharded pass uses.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::drive::{self, Computed, Job, Provenance, Ran};
use super::lock;
use super::tier::Caps;
use crate::alloy_jvm::adapter::{Budget, Machine};
use crate::alloy_jvm::{self, Jvm};
use crate::json::{Json, Value};
use crate::sha256::{self, Sha256};

const SCHEMA: u64 = 1;
const INFIX: &str = ".shard-";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Share {
    pub(super) index: usize,
    pub(super) count: usize,
}

impl Share {
    /// `--shard <index>/<count>`, the index counted from zero.
    pub(super) fn parse(spelled: &str) -> Result<Self, String> {
        let parsed = spelled
            .split_once('/')
            .and_then(|(i, n)| Some((i.parse().ok()?, n.parse().ok()?)));
        match parsed {
            Some((index, count)) if index < count => Ok(Self { index, count }),
            _ => Err(format!(
                "--shard takes <index>/<count>, the index from 0 and below the count, not {spelled}"
            )),
        }
    }
}

/// One command, the unit a shard and a child take, as the plan and the merge know it: its
/// identity, and what the committed files say it costs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Command {
    pub(super) module: String,
    pub(super) label: String,
    pub(super) key: Option<String>,
    /// Its wall time when an official pass last solved it, from `<stem>.measured.json`.
    pub(super) wall_ms: Option<u64>,
    /// Its committed CPU budget, when the committed result is a cap it hit.
    pub(super) capped_s: Option<u64>,
    /// Its committed translation size, when the committed result is not a cap it hit.
    pub(super) clauses: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Plan {
    /// For each shard, the indices of its commands in the order a child takes them.
    pub(super) shards: Vec<Vec<usize>>,
    pub(super) digest: String,
}

/// Wall microseconds per clause where no row of the document has both: the median over 130
/// fresh rows of the first sixteen-shard official pass in CI, 2026-11-30 (quartiles 62 and 245).
const FALLBACK_US_PER_CLAUSE: u64 = 120;

/// Each command's estimated milliseconds: the last official wall time; else a cap it last hit, at
/// its whole budget; else its size at the document's own rate (or the fallback); else the median
/// of the others.
fn estimates(commands: &[Command]) -> Vec<u64> {
    let median = |mut v: Vec<u64>| {
        v.sort_unstable();
        v.get(v.len() / 2).copied()
    };
    let rate = median(
        commands
            .iter()
            .filter_map(|c| c.wall_ms?.saturating_mul(1000).checked_div(c.clauses?))
            .collect(),
    )
    .unwrap_or(FALLBACK_US_PER_CLAUSE);
    let known = |c: &Command| {
        c.wall_ms
            .or_else(|| c.capped_s.map(|s| s.saturating_mul(1000)))
            .or_else(|| c.clauses.map(|n| n.saturating_mul(rate) / 1000))
    };
    let typical = median(commands.iter().filter_map(known).collect()).unwrap_or(1);
    commands
        .iter()
        .map(|c| known(c).unwrap_or(typical))
        .collect()
}

/// Longest estimated command first, each onto the least-loaded shard. The stem rotates which
/// shard a tie goes to, so documents planned apart do not all put their longest command on
/// shard 0. Nothing but the arguments is read.
pub(super) fn plan(stem: &str, commands: &[Command], count: usize) -> Plan {
    let count = count.max(1);
    let estimated = estimates(commands);
    let weight = |u: usize| estimated.get(u).copied().unwrap_or(0);
    let mut order: Vec<usize> = (0..commands.len()).collect();
    order.sort_by_key(|u| std::cmp::Reverse(weight(*u)));
    let first = rotation(stem, count);
    let mut load = vec![0u64; count];
    let mut shards: Vec<Vec<usize>> = vec![Vec::new(); count];
    for u in order {
        let lightest = (first..count)
            .chain(0..first)
            .min_by_key(|s| load.get(*s).copied().unwrap_or(u64::MAX))
            .unwrap_or(0);
        if let (Some(l), Some(shard)) = (load.get_mut(lightest), shards.get_mut(lightest)) {
            *l = l.saturating_add(weight(u));
            shard.push(u);
        }
    }
    for shard in &mut shards {
        shard.sort_unstable();
    }
    let digest = digest(commands, &shards);
    Plan { shards, digest }
}

fn rotation(stem: &str, count: usize) -> usize {
    let hex = sha256::hex(stem.as_bytes());
    let n = u64::from_str_radix(hex.get(..16).unwrap_or("0"), 16).unwrap_or(0);
    u64::try_from(count)
        .ok()
        .and_then(|c| n.checked_rem(c))
        .and_then(|r| usize::try_from(r).ok())
        .unwrap_or(0)
}

fn digest(commands: &[Command], shards: &[Vec<usize>]) -> String {
    let len = |n: usize| u64::try_from(n).unwrap_or(u64::MAX).to_be_bytes();
    let mut h = Sha256::default();
    h.field(b"assay-shard-plan/2");
    h.field(&len(shards.len()));
    for shard in shards {
        h.field(&len(shard.len()));
        for c in shard.iter().filter_map(|u| commands.get(*u)) {
            h.field(c.module.as_bytes());
            h.field(c.label.as_bytes());
        }
    }
    h.hex()
}

/// What a partial says about how its rows were measured; the merge refuses unless every partial
/// agrees with the others and with the checkout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Header {
    pub(super) stem: String,
    pub(super) commit: String,
    pub(super) share: Share,
    pub(super) plan: String,
    pub(super) jar: String,
    pub(super) adapter: String,
    pub(super) options: Vec<String>,
    pub(super) caps: Caps,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Partial {
    pub(super) header: Header,
    pub(super) rows: Vec<Computed>,
}

pub(super) fn default_dir() -> PathBuf {
    dorc_testbed::repo_root().join(".tmp").join("assay-shards")
}

pub(super) fn file_name(stem: &str, share: Share) -> String {
    format!("{stem}{INFIX}{}-of-{}.json", share.index, share.count)
}

fn names_a_partial_of(name: &str, stem: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    name.strip_prefix(stem)
        .and_then(|r| r.strip_prefix(INFIX))
        .and_then(|r| r.strip_suffix(".json"))
        .and_then(|r| r.split_once("-of-"))
        .is_some_and(|(i, n)| digits(i) && digits(n))
}

fn caps_json(caps: &Caps) -> Json {
    let opt = |n: Option<u64>| n.map_or(Json::Null, Json::Num);
    Json::obj([
        ("cpu_s", Json::Num(caps.budget.cpu_s)),
        ("wall_s", Json::Num(caps.budget.wall_s)),
        ("heap_mb", Json::Num(caps.machine.heap_mb)),
        ("procs", Json::Num(u64::from(caps.machine.procs))),
        ("batch_s", opt(caps.batch_s)),
        (
            "children",
            opt(caps.children.and_then(|c| u64::try_from(c).ok())),
        ),
    ])
}

fn read_caps(v: &Value) -> Option<Caps> {
    let nullable = |key: &str| match v.get(key)? {
        Value::Null => Some(None),
        _ => v.u64(key).map(Some),
    };
    Some(Caps {
        budget: Budget {
            cpu_s: v.u64("cpu_s")?,
            wall_s: v.u64("wall_s")?,
        },
        machine: Machine {
            heap_mb: v.u64("heap_mb")?,
            procs: u32::try_from(v.u64("procs")?).ok()?,
        },
        batch_s: nullable("batch_s")?,
        children: match nullable("children")? {
            Some(n) => Some(usize::try_from(n).ok()?),
            None => None,
        },
    })
}

/// One element per line, like the lock, so two partials diff by row.
pub(super) fn render(header: &Header, rows: &[Computed]) -> String {
    let count = |n: usize| Json::Num(u64::try_from(n).unwrap_or(u64::MAX));
    let head = Json::obj([
        ("partial", Json::Num(SCHEMA)),
        ("stem", Json::str(&header.stem)),
        ("commit", Json::str(&header.commit)),
        ("shard", count(header.share.index)),
        ("shards", count(header.share.count)),
        ("plan", Json::str(&header.plan)),
        ("jar", Json::str(&header.jar)),
        ("adapter", Json::str(&header.adapter)),
        (
            "options",
            Json::Arr(header.options.iter().map(Json::str).collect()),
        ),
        ("caps", caps_json(&header.caps)),
    ]);
    let mut lines = vec![format!("  {}", head.line())];
    for c in rows {
        let mut row = c.row.json();
        if let Json::Obj(fields) = &mut row {
            fields.push(("provenance".to_owned(), Json::str(c.provenance.name())));
            fields.push(("platform".to_owned(), Json::str(&c.platform)));
            fields.push(("solver_build".to_owned(), Json::str(&c.solver_build)));
            fields.push(("index".to_owned(), Json::Num(c.index)));
            let mut opt = |k: &str, v: Option<Json>| {
                if let Some(v) = v {
                    fields.push((k.to_owned(), v));
                }
            };
            opt("expect", c.expects.map(Json::Num));
            opt("wall_ms", c.wall_ms.map(Json::Num));
            opt("solve_ms", c.solve_ms.map(Json::Num));
            opt("note", c.note.as_deref().map(Json::str));
        }
        lines.push(format!("  {}", row.line()));
    }
    format!("[\n{}\n]\n", lines.join(",\n"))
}

pub(super) fn parse(text: &str) -> Option<Partial> {
    let Value::Arr(items) = Value::parse(text)? else {
        return None;
    };
    let (head, rows) = items.split_first()?;
    if head.u64("partial")? != SCHEMA {
        return None;
    }
    let text_of = |v: &Value, key: &str| v.str(key).map(str::to_owned);
    let header = Header {
        stem: text_of(head, "stem")?,
        commit: text_of(head, "commit")?,
        share: Share {
            index: usize::try_from(head.u64("shard")?).ok()?,
            count: usize::try_from(head.u64("shards")?).ok()?,
        },
        plan: text_of(head, "plan")?,
        jar: text_of(head, "jar")?,
        adapter: text_of(head, "adapter")?,
        options: head
            .arr("options")
            .iter()
            .map(|v| match v {
                Value::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect::<Option<_>>()?,
        caps: read_caps(head.get("caps")?)?,
    };
    let rows = rows
        .iter()
        .map(|v| {
            Some(Computed {
                row: lock::read_row(v)?,
                provenance: Provenance::parse(v.str("provenance")?)?,
                wall_ms: v.u64("wall_ms"),
                solve_ms: v.u64("solve_ms"),
                note: text_of(v, "note"),
                index: v.u64("index")?,
                expects: v.u64("expect"),
                platform: text_of(v, "platform")?,
                solver_build: text_of(v, "solver_build")?,
            })
        })
        .collect::<Option<_>>()?;
    Some(Partial { header, rows })
}

/// Written beside its name and renamed into place, so a partial that exists is a shard that ran
/// to completion.
pub(super) fn write(dir: &Path, header: &Header, rows: &[Computed]) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(file_name(&header.stem, header.share));
    let mut unfinished = path.clone().into_os_string();
    unfinished.push(".unfinished");
    std::fs::write(&unfinished, render(header, rows))?;
    std::fs::rename(&unfinished, &path)?;
    Ok(path)
}

/// Every file in `dir` named as a partial of `stem`, by name, each parsed or `None`.
fn read_all(dir: &Path, stem: &str) -> Vec<(String, Option<Partial>)> {
    let mut found: Vec<(String, Option<Partial>)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| names_a_partial_of(name, stem))
        .map(|name| {
            let parsed = std::fs::read_to_string(dir.join(&name))
                .ok()
                .and_then(|t| parse(&t));
            (name, parsed)
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// What the checkout says a complete set of partials must agree with.
#[derive(Debug)]
pub(super) struct Checkout<'a> {
    pub(super) stem: &'a str,
    pub(super) commit: &'a str,
    pub(super) jar: &'a str,
    pub(super) adapter: &'a str,
    pub(super) options: &'a [String],
    pub(super) commands: &'a [Command],
}

type Id<'a> = (&'a str, &'a str);

/// The merged rows, or every reason the partials are not one complete official pass over the
/// checkout. A gap is never filled in. Problems are reported a stage at a time, so a missing
/// shard or a foreign commit is named once rather than as every row it would also misplace.
pub(super) fn verify(
    checkout: &Checkout<'_>,
    found: &[(String, Option<Partial>)],
) -> Result<Vec<Computed>, Vec<String>> {
    let stem = checkout.stem;
    if found.is_empty() {
        return Err(vec![format!("no partial of {stem} was found")]);
    }
    let mut problems = Vec::new();
    let mut partials: Vec<(&str, &Partial)> = Vec::new();
    for (name, partial) in found {
        match partial {
            None => problems.push(format!("{name} is not a partial assay can read")),
            Some(p) if p.header.stem != stem => problems.push(format!(
                "{name} is a partial of {}, not of {stem}",
                p.header.stem
            )),
            Some(p) => partials.push((name, p)),
        }
    }
    let counts: BTreeSet<usize> = partials.iter().map(|(_, p)| p.header.share.count).collect();
    let count = match counts.iter().collect::<Vec<_>>().as_slice() {
        [one] => **one,
        [] => return Err(problems),
        many => {
            let many: Vec<String> = many.iter().map(ToString::to_string).collect();
            problems.push(format!(
                "the partials of {stem} disagree on the shard count: {}",
                many.join(", ")
            ));
            return Err(problems);
        }
    };
    for index in 0..count {
        let holders: Vec<&str> = partials
            .iter()
            .filter(|(_, p)| p.header.share.index == index)
            .map(|(name, _)| *name)
            .collect();
        match holders.as_slice() {
            [] => problems.push(format!("shard {index} of {count} of {stem} is missing")),
            [_] => {}
            many => problems.push(format!(
                "shard {index} of {count} of {stem} is present {} times: {}",
                many.len(),
                many.join(", ")
            )),
        }
    }
    let plan = plan(stem, checkout.commands, count);
    let caps = partials.first().map(|(_, p)| p.header.caps);
    for (name, p) in &partials {
        let h = &p.header;
        if h.share.index >= count {
            problems.push(format!(
                "{name} names shard {} of {count}, which no plan has",
                h.share.index
            ));
        }
        let mut differs = |what: &str, theirs: &str, ours: &str| {
            if theirs != ours {
                problems.push(format!(
                    "{name} was measured under {what} {theirs}, where this checkout has {ours}"
                ));
            }
        };
        differs("commit", &h.commit, checkout.commit);
        differs("shard plan", &h.plan, &plan.digest);
        differs("jar", &h.jar, checkout.jar);
        differs("adapter", &h.adapter, checkout.adapter);
        differs("options", &h.options.join(" "), &checkout.options.join(" "));
        if Some(h.caps) != caps {
            problems.push(format!(
                "{name} was measured under other caps than the first partial"
            ));
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    rows(checkout, &plan, &partials)
}

/// The row-level half of [`verify`]: exactly the document's commands, each once, each in the
/// shard the plan gave it, each measured under the key this checkout computes for it.
fn rows(
    checkout: &Checkout<'_>,
    plan: &Plan,
    partials: &[(&str, &Partial)],
) -> Result<Vec<Computed>, Vec<String>> {
    fn id(c: &Command) -> Id<'_> {
        (c.module.as_str(), c.label.as_str())
    }
    let stem = checkout.stem;
    let commands: BTreeMap<Id<'_>, &Command> =
        checkout.commands.iter().map(|c| (id(c), c)).collect();
    let mut problems = Vec::new();
    let mut seen: BTreeMap<Id<'_>, Vec<&str>> = BTreeMap::new();
    for (name, p) in partials {
        let share: BTreeSet<Id<'_>> = plan
            .shards
            .get(p.header.share.index)
            .into_iter()
            .flatten()
            .filter_map(|u| checkout.commands.get(*u))
            .map(id)
            .collect();
        for c in &p.rows {
            let row_id = (c.row.module.as_str(), c.row.name.as_str());
            seen.entry(row_id).or_default().push(name);
            let Some(command) = commands.get(&row_id) else {
                continue;
            };
            if !share.contains(&row_id) {
                problems.push(format!(
                    "{name} holds {}.{}, which the plan gives another shard",
                    row_id.0, row_id.1
                ));
            }
            if command.key != c.row.key {
                problems.push(format!(
                    "{name} measured {}.{} under key {}, where this checkout computes {}",
                    row_id.0,
                    row_id.1,
                    c.row.key.as_deref().unwrap_or("none"),
                    command.key.as_deref().unwrap_or("none")
                ));
            }
        }
    }
    for (row_id, holders) in &seen {
        if !commands.contains_key(row_id) {
            problems.push(format!(
                "{} holds {}.{}, which is no command of {stem}",
                holders.join(", "),
                row_id.0,
                row_id.1
            ));
        } else if holders.len() > 1 {
            problems.push(format!(
                "{}.{} is measured more than once: {}",
                row_id.0,
                row_id.1,
                holders.join(", ")
            ));
        }
    }
    for row_id in commands.keys().filter(|k| !seen.contains_key(*k)) {
        problems.push(format!("{}.{} is in no partial", row_id.0, row_id.1));
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(partials
        .iter()
        .flat_map(|(_, p)| p.rows.iter().cloned())
        .collect())
}

/// Why a merge stopped before judging anything.
#[derive(Debug)]
pub(super) enum Refusal {
    /// The checkout could not be surveyed: no JVM, no adapter, no digests.
    Runner(String),
    /// The partials are not one complete pass over the checkout.
    Gap(Vec<String>),
}

/// The rows the partials in `dir` measured, verified against a survey of the checkout; or, when
/// the survey stops (a lint), that stop, exactly as an unsharded pass would report it.
pub(super) fn merged(
    jvm: &Jvm,
    job: &Job<'_>,
    commit: Option<&str>,
    dir: &Path,
) -> Result<Ran, Refusal> {
    let (commands, options, stops) = drive::layout(jvm, job).map_err(Refusal::Runner)?;
    if !stops.is_empty() {
        return Ok(Ran {
            stops,
            ..Ran::default()
        });
    }
    let commit = commit.ok_or_else(|| {
        Refusal::Gap(vec![
            "the checkout has no commit to hold the partials against".to_owned(),
        ])
    })?;
    let jar = alloy_jvm::jar_digest().map_err(Refusal::Runner)?;
    let adapter = alloy_jvm::adapter_digest().map_err(Refusal::Runner)?;
    let found = read_all(dir, job.stem);
    tracing::info!("merging {} partials from {}", found.len(), dir.display());
    let checkout = Checkout {
        stem: job.stem,
        commit,
        jar: &jar,
        adapter: &adapter,
        options: &options,
        commands: &commands,
    };
    let mut rows = verify(&checkout, &found).map_err(Refusal::Gap)?;
    drive::in_document_order(&mut rows, job.modules);
    Ok(Ran {
        rows,
        ..Ran::default()
    })
}

#[cfg(test)]
mod tests {
    use super::{
        Checkout, Command, Computed, Partial, Share, estimates, file_name, names_a_partial_of,
        parse, plan, render, verify,
    };
    use crate::alloy_jvm::adapter::Size;
    use crate::assay::drive::{self, Provenance};
    use crate::assay::lock::{Outcome, Row};
    use crate::assay::tier::Tier;

    fn command(module: &str, label: &str) -> Command {
        Command {
            module: module.to_owned(),
            label: label.to_owned(),
            key: Some(format!("key of {module}.{label}")),
            wall_ms: None,
            capped_s: None,
            clauses: None,
        }
    }

    fn sized(module: &str, label: &str, clauses: Option<u64>) -> Command {
        Command {
            clauses,
            ..command(module, label)
        }
    }

    fn document() -> Vec<Command> {
        vec![
            sized("laws", "a", Some(10_000)),
            sized("laws", "b", Some(300_000)),
            sized("laws", "c", None),
            sized("book_x", "every_site", Some(150_000)),
            sized("book_x", "site_1", Some(50_000)),
            sized("book_x", "site_2", Some(50_000)),
            sized("book_x", "x", Some(5_000)),
        ]
    }

    fn measured(c: &Command, index: u64) -> Computed {
        Computed {
            row: Row {
                module: c.module.clone(),
                name: c.label.clone(),
                kind: "check".to_owned(),
                scope: "4 but 3 Int".to_owned(),
                result: Outcome::NoCounterexample,
                phase: None,
                budget: Some(7200),
                heap: None,
                size: Some(Size {
                    primary_vars: 3,
                    vars: 5,
                    clauses: 8,
                }),
                key: c.key.clone(),
                message: None,
            },
            provenance: Provenance::Fresh,
            wall_ms: Some(1200),
            solve_ms: Some(900),
            note: None,
            index,
            expects: None,
            platform: "linux".to_owned(),
            solver_build: "jar-bundled".to_owned(),
        }
    }

    const OPTIONS: &str = "{\"solver\":\"glucose\"}";

    /// Every shard of `commands`, each partial rendered and read back, as a merge would find them.
    fn sharded(commands: &[Command], count: usize) -> Vec<(String, Option<Partial>)> {
        let drawn = plan("w", commands, count);
        let mut caps = Tier::Official.caps();
        caps.children = Some(1);
        (0..count)
            .map(|index| {
                let share = Share { index, count };
                let header = super::Header {
                    stem: "w".to_owned(),
                    commit: "c0ffee".to_owned(),
                    share,
                    plan: drawn.digest.clone(),
                    jar: "jar".to_owned(),
                    adapter: "adapter".to_owned(),
                    options: vec![OPTIONS.to_owned()],
                    caps,
                };
                let rows: Vec<Computed> = drawn.shards[index]
                    .iter()
                    .map(|u| &commands[*u])
                    .zip(0..)
                    .map(|(c, i)| measured(c, i))
                    .collect();
                let text = render(&header, &rows);
                (file_name("w", share), parse(&text))
            })
            .collect()
    }

    fn merge(
        commands: &[Command],
        found: &[(String, Option<Partial>)],
    ) -> Result<Vec<Computed>, Vec<String>> {
        let options = vec![OPTIONS.to_owned()];
        let checkout = Checkout {
            stem: "w",
            commit: "c0ffee",
            jar: "jar",
            adapter: "adapter",
            options: &options,
            commands,
        };
        verify(&checkout, found)
    }

    fn refused(found: &[(String, Option<Partial>)]) -> String {
        merge(&document(), found)
            .expect_err("the merge should refuse")
            .join("\n")
    }

    fn partial(found: &mut [(String, Option<Partial>)], index: usize) -> &mut Partial {
        found[index].1.as_mut().expect("the partial reads back")
    }

    #[test]
    fn the_plan_covers_every_command_exactly_once_for_any_shard_count() {
        // Pins `shard-plan-is-a-pure-function-of-committed-input`, and that no command is lost or doubled.
        let commands = document();
        for count in [1, 2, 3, 5, 11] {
            let drawn = plan("w", &commands, count);
            assert_eq!(drawn, plan("w", &document(), count), "{count} shards");
            assert_eq!(drawn.shards.len(), count);
            let mut every: Vec<usize> = drawn.shards.iter().flatten().copied().collect();
            every.sort_unstable();
            assert_eq!(
                every,
                (0..commands.len()).collect::<Vec<_>>(),
                "{count} shards"
            );
            if count >= commands.len() {
                assert!(drawn.shards.iter().all(|s| s.len() <= 1), "{count} shards");
            }
        }
    }

    #[test]
    fn a_conjunction_and_its_lines_in_different_shards_disagree_as_they_would_unsharded() {
        // Pins `the-merge-compares-a-conjunction-with-its-members`: the construction finding is
        // read off the merged rows, wherever each was measured.
        let commands = document();
        let conjunctions = vec![(
            "book_x".to_owned(),
            vec!["site_1".to_owned(), "site_2".to_owned()],
        )];
        let drawn = plan("w", &commands, 3);
        let shard_of = |label: &str| {
            let at = commands.iter().position(|c| c.label == label);
            drawn
                .shards
                .iter()
                .position(|s| at.is_some_and(|u| s.contains(&u)))
        };
        assert_ne!(
            shard_of("every_site"),
            shard_of("site_2"),
            "the case needs them apart: {:?}",
            drawn.shards
        );
        let mut found = sharded(&commands, 3);
        for (_, p) in &mut found {
            for c in &mut p.as_mut().expect("the partial reads back").rows {
                if c.row.name == "site_2" {
                    c.row.result = Outcome::Counterexample;
                }
            }
        }
        let merged = merge(&commands, &found).expect("a complete set merges");
        let unsharded: Vec<Computed> = commands
            .iter()
            .map(|c| {
                let mut row = measured(c, 0);
                if c.label == "site_2" {
                    row.row.result = Outcome::Counterexample;
                }
                row
            })
            .collect();
        assert_eq!(
            crate::assay::pass::disagreements(&merged, &conjunctions),
            ["book_x"]
        );
        assert_eq!(
            crate::assay::pass::disagreements(&unsharded, &conjunctions),
            ["book_x"]
        );
    }

    #[test]
    fn a_cost_is_the_last_timing_else_a_whole_budget_else_size_else_the_median() {
        // Pins the balance the plan draws: a known cap hit is the costliest thing it can know of,
        // and a command it knows nothing about is ordinary, not the worst case.
        let timed = Command {
            wall_ms: Some(4_000),
            clauses: Some(40_000),
            ..command("laws", "timed")
        };
        let capped = Command {
            capped_s: Some(7200),
            ..command("laws", "capped")
        };
        let sized = Command {
            clauses: Some(10_000),
            ..command("laws", "sized")
        };
        let unknown = command("laws", "unknown");
        let commands = [timed, capped, sized.clone(), unknown, sized.clone()];
        // The document's own rate is 100 µs per clause, from the one row with both.
        assert_eq!(
            estimates(&commands),
            [4_000, 7_200_000, 1_000, 4_000, 1_000],
            "the unknown takes the upper median of 1000, 1000, 4000, and 7200000"
        );
        assert_eq!(
            estimates(&[sized]),
            [1_200],
            "with no timing anywhere, the measured fallback rate of 120 µs per clause"
        );
    }

    #[test]
    fn known_cap_hits_go_one_to_a_shard_before_anything_shares_one() {
        // Pins the plan's answer to the long tail: a shard's wall clock is floored by its cap hits.
        let mut commands: Vec<Command> = (0..12)
            .map(|i| sized("laws", &format!("small_{i}"), Some(20_000)))
            .collect();
        commands.extend((0..4).map(|i| Command {
            capped_s: Some(7200),
            ..command("laws", &format!("capped_{i}"))
        }));
        let drawn = plan("w", &commands, 4);
        for shard in &drawn.shards {
            let capped = shard
                .iter()
                .filter(|u| commands[**u].capped_s.is_some())
                .count();
            assert_eq!(capped, 1, "{:?}", drawn.shards);
        }
    }

    #[test]
    fn merging_a_sharded_fixture_gives_back_the_unsharded_rows() {
        // Pins `merge-refuses-any-gap`'s other half: a complete set of partials is the unsharded pass's rows, in its order.
        let (entries, compiled) = drive::fixture();
        let units = drive::described(&drive::ordered(entries.clone()), &[]);
        let all: Vec<Computed> = entries
            .iter()
            .map(|e| {
                let command = Command {
                    key: e.key.clone(),
                    ..command(&e.module, &e.info.label)
                };
                measured(&command, e.info.index)
            })
            .collect();
        let mut unsharded = all.clone();
        drive::in_document_order(&mut unsharded, &compiled.modules);
        for count in [1, 2, 3, 7, all.len() + 2] {
            let drawn = plan("w", &units, count);
            let found: Vec<(String, Option<Partial>)> = sharded(&units, count)
                .into_iter()
                .zip(&drawn.shards)
                .map(|((name, p), mine)| {
                    let mut p = p.expect("the partial reads back");
                    p.rows = mine
                        .iter()
                        .map(|u| &units[*u])
                        .map(|c| {
                            all.iter()
                                .find(|r| r.row.module == c.module && r.row.name == c.label)
                                .expect("every command was measured")
                                .clone()
                        })
                        .collect();
                    (name, parse(&render(&p.header, &p.rows)))
                })
                .collect();
            let mut merged = merge(&units, &found).expect("a complete set merges");
            drive::in_document_order(&mut merged, &compiled.modules);
            assert_eq!(merged, unsharded, "{count} shards");
        }
    }

    #[test]
    fn a_missing_shard_refuses_and_is_never_read_as_unrun() {
        // Pins `merge-refuses-any-gap`: every index 0..N-1 is present.
        let mut found = sharded(&document(), 3);
        found.remove(1);
        assert!(refused(&found).contains("shard 1 of 3 of w is missing"));
        assert!(refused(&[]).contains("no partial of w was found"));
    }

    #[test]
    fn a_shard_present_twice_refuses() {
        // Pins `merge-refuses-any-gap`: every index is present exactly once.
        let mut found = sharded(&document(), 3);
        let again = found[0].1.clone();
        found.push(("w.shard-0-of-3.copy.json".to_owned(), again));
        assert!(refused(&found).contains("shard 0 of 3 of w is present 2 times"));
    }

    #[test]
    fn partials_disagreeing_on_the_shard_count_refuse() {
        // Pins `merge-refuses-any-gap`: every partial names the same N.
        let mut found = sharded(&document(), 3);
        found.push(sharded(&document(), 2).remove(0));
        assert!(refused(&found).contains("disagree on the shard count: 2, 3"));
    }

    #[test]
    fn a_partial_of_another_commit_refuses() {
        // Pins `merge-refuses-any-gap`: every partial names the checkout's commit.
        let mut found = sharded(&document(), 3);
        partial(&mut found, 2).header.commit = "decade".to_owned();
        assert!(refused(&found).contains("under commit decade, where this checkout has c0ffee"));
    }

    #[test]
    fn a_partial_drawn_from_another_plan_refuses() {
        // Pins `merge-refuses-any-gap`: every partial names the plan digest the merge computes.
        let mut found = sharded(&document(), 3);
        partial(&mut found, 0).header.plan = "another".to_owned();
        assert!(refused(&found).contains("under shard plan another"));
    }

    #[test]
    fn a_partial_from_another_jar_adapter_or_options_refuses() {
        // Pins `merge-refuses-any-gap`: every partial names the merge's jar, adapter, and options.
        let mut found = sharded(&document(), 3);
        partial(&mut found, 0).header.jar = "old-jar".to_owned();
        assert!(refused(&found).contains("under jar old-jar"));
        let mut found = sharded(&document(), 3);
        partial(&mut found, 1).header.adapter = "old-adapter".to_owned();
        assert!(refused(&found).contains("under adapter old-adapter"));
        let mut found = sharded(&document(), 3);
        partial(&mut found, 2).header.options = vec!["{\"solver\":\"sat4j\"}".to_owned()];
        assert!(refused(&found).contains("under options {\"solver\":\"sat4j\"}"));
    }

    #[test]
    fn partials_measured_under_different_caps_refuse() {
        // Pins `caps-are-unchanged`: every shard measured each command under the same caps.
        let mut found = sharded(&document(), 3);
        partial(&mut found, 1).header.caps.budget.cpu_s = 60;
        assert!(refused(&found).contains("other caps than the first partial"));
    }

    #[test]
    fn a_command_in_no_partial_refuses() {
        // Pins `merge-refuses-any-gap`: the union holds every command the document compiles to.
        let mut found = sharded(&document(), 3);
        let p = found
            .iter_mut()
            .filter_map(|(_, p)| p.as_mut())
            .find(|p| !p.rows.is_empty())
            .expect("some shard holds rows");
        let dropped = p.rows.remove(0);
        let refusal = refused(&found);
        assert!(
            refusal.contains(&format!(
                "{}.{} is in no partial",
                dropped.row.module, dropped.row.name
            )),
            "{refusal}"
        );
    }

    #[test]
    fn a_command_measured_twice_refuses() {
        // Pins `merge-refuses-any-gap`: the union holds no command twice.
        let mut found = sharded(&document(), 2);
        let twice = partial(&mut found, 0).rows[0].clone();
        partial(&mut found, 1).rows.push(twice.clone());
        let refusal = refused(&found);
        assert!(
            refusal.contains(&format!(
                "{}.{} is measured more than once",
                twice.row.module, twice.row.name
            )),
            "{refusal}"
        );
    }

    #[test]
    fn a_row_of_no_command_of_the_document_refuses() {
        // Pins `merge-refuses-any-gap`: the union holds nothing the document does not compile to.
        let mut found = sharded(&document(), 3);
        let ghost = measured(&command("laws", "ghost"), 9);
        partial(&mut found, 0).rows.push(ghost);
        assert!(refused(&found).contains("holds laws.ghost, which is no command of w"));
    }

    #[test]
    fn a_row_outside_its_shards_share_refuses() {
        // Pins `shard-plan-is-a-pure-function-of-committed-input`: every process drew one plan and solved its own share.
        let mut found = sharded(&document(), 2);
        let moved = partial(&mut found, 0).rows.remove(0);
        partial(&mut found, 1).rows.push(moved.clone());
        assert!(refused(&found).contains(&format!(
            "holds {}.{}, which the plan gives another shard",
            moved.row.module, moved.row.name
        )));
    }

    #[test]
    fn a_row_measured_under_another_key_refuses() {
        // Pins `prop-lock-honest`: a merged row answers for the text this checkout compiles.
        let mut found = sharded(&document(), 3);
        let p = found
            .iter_mut()
            .filter_map(|(_, p)| p.as_mut())
            .find(|p| !p.rows.is_empty())
            .expect("some shard holds rows");
        p.rows[0].row.key = Some("stale".to_owned());
        assert!(refused(&found).contains("under key stale, where this checkout computes key of"));
    }

    #[test]
    fn an_unreadable_partial_or_one_of_another_document_refuses() {
        // Pins `merge-refuses-any-gap`: nothing the merge cannot read or place is skipped over.
        let mut found = sharded(&document(), 3);
        found[1].1 = None;
        assert!(refused(&found).contains("w.shard-1-of-3.json is not a partial assay can read"));
        let mut found = sharded(&document(), 3);
        partial(&mut found, 1).header.stem = "v".to_owned();
        assert!(refused(&found).contains("is a partial of v, not of w"));
    }

    #[test]
    fn only_a_finished_partial_of_the_document_is_discovered() {
        // Pins `a-shard-writes-a-partial-never-a-lock`: a write cut short is never read as a shard.
        assert!(names_a_partial_of("w.shard-0-of-3.json", "w"));
        assert!(!names_a_partial_of("w.shard-0-of-3.json.unfinished", "w"));
        assert!(!names_a_partial_of("w.b.shard-0-of-3.json", "w"));
        assert!(!names_a_partial_of("w.shard-x.shard-0-of-3.json", "w"));
        assert!(!names_a_partial_of("w.lock.json", "w"));
    }

    #[test]
    fn a_share_is_an_index_below_its_count() {
        // Pins `shards-are-official-tier-only`'s spelling: a malformed share is a usage error.
        assert_eq!(
            Share::parse("3/16"),
            Ok(Share {
                index: 3,
                count: 16
            })
        );
        for bad in ["16/16", "0/0", "1", "a/2", "-1/2"] {
            assert!(Share::parse(bad).is_err(), "{bad}");
        }
    }
}
