//! Pricing (`notes/30Y` § 2.5): one written command of one document, solved fresh with what its
//! green needs beside it, at its written scope or another, under the official tier's caps or
//! others, and recorded without judging. A price file is a kind of its own in a directory of its
//! own: nothing that judges, merges, plans, caches, or replays reads one.

use std::fmt::Write as _;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use super::alloy::{self, Head, Item, Tok};
use super::drive::Computed;
use super::tier::{Caps, Tier, with_overrides};
use super::{DOC_SUFFIX, REFUSED, RUNNER_FAILED, is_shared_half, md_fences};
use crate::alloy_jvm::adapter::human;
use crate::json::{Json, Value};
use crate::sha256::Sha256;

const SCHEMA: u64 = 1;

/// A scope clause as asked, without `for` or `expect`. Only sizes, names, commas, and dots, so
/// that in a command's place it can close no brace, open no comment, and add no `expect`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Clause(String);

impl Clause {
    pub(super) fn parse(spelled: &str) -> Result<Self, String> {
        let words: Vec<&str> = spelled.split_whitespace().collect();
        let sized = |w: &&str| {
            w.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '\'' | ',' | '.'))
        };
        match words.as_slice() {
            [] => Err("--scope names a clause, such as `5 but 4 Int, 12 Claim`".to_owned()),
            ["for", ..] => Err("name the clause without its `for`".to_owned()),
            _ if words.contains(&"expect") => Err(
                "name the clause without `expect`: the written command keeps its own".to_owned(),
            ),
            _ if !words.iter().all(sized) => Err(format!(
                "`{spelled}` holds more than sizes, names, commas, and dots"
            )),
            _ => Ok(Self(words.join(" "))),
        }
    }

    pub(super) fn as_str(&self) -> &str {
        &self.0
    }
}

/// What one price asks for: a command, and a clause to put in place of its written one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Asked {
    /// `[module.]command`, as spelled; it also names the price's file.
    pub(super) command: String,
    pub(super) scope: Option<Clause>,
}

impl Asked {
    fn label(&self) -> &str {
        self.command
            .split_once('.')
            .map_or(self.command.as_str(), |(_, label)| label)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Unpriceable {
    Unwritten,
    WrittenMoreThanOnce(usize),
    Unscoped,
}

impl std::fmt::Display for Unpriceable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unwritten => write!(
                f,
                "is written in no alloy fence of the document or its shared halves"
            ),
            Self::WrittenMoreThanOnce(n) => write!(f, "is written {n} times"),
            Self::Unscoped => write!(f, "has no scope clause of its own to replace"),
        }
    }
}

/// Puts the asked clause in place of the command's written one, in memory, in whichever text
/// holds the command (the document or a shared half). An unscoped premise twin compiles with its
/// law's clause, so it follows. Returns the written clause where the asked one differs from it.
pub(super) fn rescope(
    texts: &mut [Option<String>],
    asked: &Asked,
) -> Result<Option<String>, Unpriceable> {
    let Some(clause) = &asked.scope else {
        return Ok(None);
    };
    let found: Vec<(usize, Option<Range<usize>>)> = texts
        .iter()
        .enumerate()
        .flat_map(|(i, t)| {
            clauses(t.as_deref().unwrap_or(""), asked.label())
                .into_iter()
                .map(move |r| (i, r))
        })
        .collect();
    let (source, range) = match found.as_slice() {
        [] => return Err(Unpriceable::Unwritten),
        [(i, Some(r))] => (*i, r.clone()),
        [(_, None)] => return Err(Unpriceable::Unscoped),
        many => return Err(Unpriceable::WrittenMoreThanOnce(many.len())),
    };
    let text = texts
        .get_mut(source)
        .and_then(Option::as_mut)
        .ok_or(Unpriceable::Unwritten)?;
    let written = text
        .get(range.clone())
        .ok_or(Unpriceable::Unwritten)?
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    text.replace_range(range, clause.as_str());
    Ok((written != clause.as_str()).then_some(written))
}

/// Each command named `label` in an `alloy` fence of `text`: the byte range of its own scope
/// clause with any `expect` left out, or `None` for a command written without one.
fn clauses(text: &str, label: &str) -> Vec<Option<Range<usize>>> {
    let line_starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(i, _)| i.saturating_add(1)))
        .collect();
    let mut found = Vec::new();
    for fence in md_fences(text).into_iter().filter(|f| f.alloy) {
        let joined = fence.lines.join("\n");
        let mut fence_starts = Vec::new();
        let mut at = 0usize;
        for line in &fence.lines {
            fence_starts.push(at);
            at = at.saturating_add(line.len()).saturating_add(1);
        }
        // An offset into the joined fence is a column on one of its lines, which are the text's.
        let in_text = |offset: usize| {
            let k = fence_starts
                .partition_point(|s| *s <= offset)
                .saturating_sub(1);
            let line = fence.first_line.saturating_sub(1).saturating_add(k);
            let column = offset.saturating_sub(fence_starts.get(k).copied().unwrap_or(0));
            line_starts
                .get(line)
                .map_or(text.len(), |s| s.saturating_add(column))
        };
        for item in alloy::items(&joined, fence.first_line) {
            if let Head::Command {
                name: Some(name),
                scope,
                ..
            } = item.head()
                && name == label
            {
                found.push(scope.and_then(|s| own_clause(&item, &s)).map(|r| {
                    in_text(item.start.saturating_add(r.start))
                        ..in_text(item.start.saturating_add(r.end))
                }));
            }
        }
    }
    found
}

fn own_clause(item: &Item, scope: &str) -> Option<Range<usize>> {
    let start = item.text.len().checked_sub(scope.len())?;
    let end = match item.toks.as_slice() {
        [.., e, n] if alloy::text(&item.text, e) == "expect" && n.kind == Tok::Number => {
            item.text.get(..e.start)?.trim_end().len()
        }
        _ => item.text.len(),
    };
    (start < end).then_some(start..end)
}

/// The official tier's caps with one child, then the overrides: by default a price says whether
/// the command would lock, and no sibling solve shares its processors.
pub(super) fn caps(overrides: &[String]) -> Result<Caps, String> {
    let mut caps = Tier::Official.caps();
    caps.children = Some(1);
    with_overrides(caps, overrides)
}

/// One price as measured. Its header has no share and no plan, so the merge, which reads only
/// partials, cannot take it for one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Priced {
    /// The document, repository-relative.
    pub(super) spec: String,
    pub(super) asked: Asked,
    /// The clause the asked one stood in for, where they differ.
    pub(super) written: Option<String>,
    pub(super) commit: String,
    pub(super) caps: Caps,
    pub(super) rows: Vec<Computed>,
}

impl Priced {
    pub(super) fn render(&self) -> String {
        let opt = |s: Option<&str>| s.map_or(Json::Null, Json::str);
        let head = Json::obj([
            ("price", Json::Num(SCHEMA)),
            ("spec", Json::str(&self.spec)),
            ("command", Json::str(&self.asked.command)),
            ("scope", opt(self.asked.scope.as_ref().map(Clause::as_str))),
            ("written", opt(self.written.as_deref())),
            ("commit", Json::str(&self.commit)),
            ("caps", self.caps.json()),
        ]);
        let mut lines = vec![format!("  {}", head.line())];
        lines.extend(self.rows.iter().map(|c| format!("  {}", c.json().line())));
        format!("[\n{}\n]\n", lines.join(",\n"))
    }

    pub(super) fn parse(text: &str) -> Option<Self> {
        let Value::Arr(items) = Value::parse(text)? else {
            return None;
        };
        let (head, rows) = items.split_first()?;
        if head.u64("price")? != SCHEMA {
            return None;
        }
        Some(Self {
            spec: head.str("spec")?.to_owned(),
            asked: Asked {
                command: head.str("command")?.to_owned(),
                scope: head.str("scope").map(Clause::parse).transpose().ok()?,
            },
            written: head.str("written").map(str::to_owned),
            commit: head.str("commit")?.to_owned(),
            caps: Caps::read(head.get("caps")?)?,
            rows: rows.iter().map(Computed::read).collect::<Option<_>>()?,
        })
    }
}

fn stem_of(spec: &str) -> String {
    let name = Path::new(spec)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    name.strip_suffix(DOC_SUFFIX).unwrap_or(&name).to_owned()
}

pub(super) fn default_dir() -> PathBuf {
    dorc_testbed::repo_root().join(".tmp").join("assay-price")
}

/// Named by all that makes two prices different measurements, so a rerun replaces its own file
/// and the table finds each entry's file without a listing.
pub(super) fn file_name(stem: &str, asked: &Asked, caps: &Caps) -> String {
    let mut h = Sha256::default();
    h.field(asked.scope.as_ref().map_or("", Clause::as_str).as_bytes());
    h.field(caps.json().line().as_bytes());
    let hex = h.hex();
    format!(
        "{stem}.{}.{}.json",
        asked.command,
        hex.get(..12).unwrap_or(&hex)
    )
}

/// A price's last act: its file, then its table on stdout. Exit 0 whatever the rows say.
pub(super) fn record(priced: &Priced) -> u8 {
    let dir = default_dir();
    let path = dir.join(file_name(
        &stem_of(&priced.spec),
        &priced.asked,
        &priced.caps,
    ));
    let mut unfinished = path.clone().into_os_string();
    unfinished.push(".unfinished");
    let written = std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&unfinished, priced.render()))
        .and_then(|()| std::fs::rename(&unfinished, &path));
    match written {
        Ok(()) => {
            print!("{}", table(std::slice::from_ref(priced), &[]));
            println!("\nprice: {}", path.display());
            0
        }
        Err(e) => {
            eprintln!("assay: writing {}: {e}", path.display());
            RUNNER_FAILED
        }
    }
}

const COLUMNS: [&str; 16] = [
    "spec",
    "command",
    "scope",
    "written",
    "result",
    "expect",
    "phase",
    "translation",
    "search",
    "wall",
    "clauses",
    "primary vars",
    "caps",
    "platform",
    "solver",
    "commit",
];

fn table_row(out: &mut String, cells: &[String]) {
    let cells: Vec<String> = cells
        .iter()
        .map(|c| c.replace('|', "\\|").replace(['\n', '\r'], " "))
        .collect();
    let _ = writeln!(out, "| {} |", cells.join(" | "));
}

/// One line per row measured, and one per entry that left no price behind. `scope` is what Alloy
/// ran, and `written` the clause the document carries where the entry asked another.
pub(super) fn table(priced: &[Priced], missing: &[(String, Asked)]) -> String {
    let mut out = format!(
        "| {} |\n|{}\n",
        COLUMNS.join(" | "),
        " --- |".repeat(COLUMNS.len())
    );
    let ms = |n: Option<u64>| n.map_or_else(String::new, |n| human(Duration::from_millis(n)));
    let num = |n: Option<u64>| n.map_or_else(String::new, |n| n.to_string());
    for p in priced {
        let caps = format!(
            "{}s cpu, {}s wall, {} MB",
            p.caps.budget.cpu_s, p.caps.budget.wall_s, p.caps.machine.heap_mb
        );
        for c in &p.rows {
            let row = &c.row;
            table_row(
                &mut out,
                &[
                    stem_of(&p.spec),
                    format!("{}.{}", row.module, row.name),
                    row.scope.clone(),
                    p.written.clone().unwrap_or_default(),
                    row.result.name().to_owned(),
                    num(c.expects),
                    row.phase.clone().unwrap_or_default(),
                    ms(c.translation_ms),
                    ms(c.search_ms),
                    ms(c.wall_ms),
                    num(row.size.map(|s| s.clauses)),
                    num(row.size.map(|s| s.primary_vars)),
                    caps.clone(),
                    c.platform.clone(),
                    c.solver_build.clone(),
                    p.commit.get(..12).unwrap_or(&p.commit).to_owned(),
                ],
            );
        }
    }
    for (spec, asked) in missing {
        let mut cells = vec![
            stem_of(spec),
            asked.command.clone(),
            asked
                .scope
                .as_ref()
                .map_or_else(String::new, |c| c.as_str().to_owned()),
            String::new(),
            "no result".to_owned(),
        ];
        cells.resize(COLUMNS.len(), String::new());
        table_row(&mut out, &cells);
    }
    out
}

/// Where a pushed price branch keeps its request; a dispatch's `request` input stands in for it.
const REQUEST_FILE: &str = ".github/assay-price.json";
const REQUEST_INPUT: &str = "ASSAY_PRICE_REQUEST";
/// One hosted job's share of its six hours: the batch cap `ci:assay-shard` gives a shard in the
/// root `mise.toml`, and the heap a 16 GB runner holds beside a native solver and the system.
const HOSTED_BATCH_S: u64 = 18_000;
const HOSTED_HEAP_MB: u64 = 12_288;
/// The caps an entry may name, by their request key and their spelling after assay's `--`.
const ENTRY_CAPS: [(&str, &str); 3] = [
    ("cpu", "--cpu"),
    ("timeout", "--timeout"),
    ("heap", "--heap"),
];

/// One price a request asks for, on a hosted runner of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Entry {
    spec: String,
    asked: Asked,
    /// The caps the entry names, spelled as after assay's `--`; the hosted ones go first.
    caps: Vec<String>,
}

impl Entry {
    fn cap_args(&self) -> Vec<String> {
        let mut args = vec![
            "--batch-timeout".to_owned(),
            HOSTED_BATCH_S.to_string(),
            "--children".to_owned(),
            "1".to_owned(),
        ];
        args.extend(self.caps.iter().cloned());
        args
    }

    fn name(&self) -> String {
        let mut name = format!("{} {}", stem_of(&self.spec), self.asked.command);
        if let Some(clause) = &self.asked.scope {
            let _ = write!(name, " at {}", clause.as_str());
        }
        if !self.caps.is_empty() {
            let _ = write!(name, " under {}", self.caps.join(" "));
        }
        name
    }

    fn args(&self) -> Vec<String> {
        let mut args = vec!["--price".to_owned(), self.asked.command.clone()];
        if let Some(clause) = &self.asked.scope {
            args.extend(["--scope".to_owned(), clause.as_str().to_owned()]);
        }
        args.push(
            dorc_testbed::repo_root()
                .join(&self.spec)
                .display()
                .to_string(),
        );
        args.push("--".to_owned());
        args.extend(self.cap_args());
        args
    }
}

fn entry(v: &Value) -> Result<Entry, String> {
    let Value::Obj(fields) = v else {
        return Err("is not an object".to_owned());
    };
    if let Some((key, _)) = fields
        .iter()
        .find(|(k, _)| !matches!(k.as_str(), "spec" | "command" | "scope" | "caps"))
    {
        return Err(format!(
            "names `{key}`; an entry names spec, command, scope, and caps"
        ));
    }
    let spec = v.str("spec").ok_or("names no spec")?;
    let name = Path::new(spec)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");
    if !name.ends_with(DOC_SUFFIX)
        || is_shared_half(name)
        || Path::new(spec).is_absolute()
        || spec.split(['/', '\\']).any(|p| p == "..")
    {
        return Err(format!(
            "names {spec}, which is no repository-relative <stem>{DOC_SUFFIX} other than a shared half"
        ));
    }
    let command = v.str("command").ok_or("names no command")?;
    let plain = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if command.split('.').count() > 2 || !command.split('.').all(plain) {
        return Err(format!("names {command}, which is no [module.]command"));
    }
    let scope = match v.get("scope") {
        None | Some(Value::Null) => None,
        Some(Value::Str(s)) => Some(Clause::parse(s)?),
        Some(_) => return Err("names a scope that is not a string".to_owned()),
    };
    let mut caps = Vec::new();
    match v.get("caps") {
        None | Some(Value::Null) => {}
        Some(Value::Obj(given)) => {
            for (key, n) in given {
                let flag = ENTRY_CAPS
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, flag)| *flag)
                    .ok_or_else(|| format!("caps `{key}`; an entry caps cpu, timeout, and heap"))?;
                let Value::Num(n) = n else {
                    return Err(format!("caps {key} at something other than a number"));
                };
                caps.extend([flag.to_owned(), n.clone()]);
            }
        }
        Some(_) => return Err("names caps that are not an object".to_owned()),
    }
    let entry = Entry {
        spec: spec.to_owned(),
        asked: Asked {
            command: command.to_owned(),
            scope,
        },
        caps,
    };
    let effective = self::caps(&entry.cap_args())?;
    let Caps {
        budget, machine, ..
    } = effective;
    if budget.cpu_s.max(budget.wall_s) > HOSTED_BATCH_S {
        return Err(format!(
            "asks {}s of CPU and {}s of wall clock, past the {HOSTED_BATCH_S}s a hosted job holds; name both",
            budget.cpu_s, budget.wall_s
        ));
    }
    if machine.heap_mb > HOSTED_HEAP_MB {
        return Err(format!(
            "asks a heap of {} MB, past the {HOSTED_HEAP_MB} MB a hosted runner holds",
            machine.heap_mb
        ));
    }
    Ok(entry)
}

/// A request's entries, or every problem with them: a JSON array of objects, each naming `spec`
/// (repository-relative) and `command` (`[module.]command`), and at will `scope` (a clause
/// without `for`) and `caps` (`cpu`, `timeout`, `heap`).
pub(super) fn entries(text: &str) -> Result<Vec<Entry>, Vec<String>> {
    let Some(Value::Arr(items)) = Value::parse(text) else {
        return Err(vec![
            "the request is not a JSON array of entries".to_owned(),
        ]);
    };
    if items.is_empty() {
        return Err(vec!["the request names no entry".to_owned()]);
    }
    let (mut found, mut problems) = (Vec::new(), Vec::new());
    for (i, item) in items.iter().enumerate() {
        match entry(item) {
            Ok(e) => found.push(e),
            Err(why) => problems.push(format!("entry {i} {why}")),
        }
    }
    if problems.is_empty() {
        Ok(found)
    } else {
        Err(problems)
    }
}

/// The job matrix: each entry's index, which is all its job reads, and a name for the run's page.
pub(super) fn matrix(entries: &[Entry]) -> Json {
    Json::Arr(
        entries
            .iter()
            .zip(0u64..)
            .map(|(e, index)| {
                Json::obj([("index", Json::Num(index)), ("name", Json::str(e.name()))])
            })
            .collect(),
    )
}

fn request_text() -> Result<String, String> {
    if let Ok(text) = std::env::var(REQUEST_INPUT)
        && !text.trim().is_empty()
    {
        return Ok(text);
    }
    std::fs::read_to_string(dorc_testbed::repo_root().join(REQUEST_FILE)).map_err(|_| {
        format!(
            "no request: commit one at {REQUEST_FILE} on the pushed branch, or dispatch with the `request` input"
        )
    })
}

fn table_of(entries: &[Entry]) -> ExitCode {
    let (mut priced, mut missing) = (Vec::new(), Vec::new());
    for e in entries {
        let found = caps(&e.cap_args()).ok().and_then(|effective| {
            let path = default_dir().join(file_name(&stem_of(&e.spec), &e.asked, &effective));
            Priced::parse(&std::fs::read_to_string(path).ok()?)
        });
        match found {
            Some(p) => priced.push(p),
            None => missing.push((e.spec.clone(), e.asked.clone())),
        }
    }
    print!("{}", table(&priced, &missing));
    if missing.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// `assay-price matrix | entry <index> | table`: CI's side of a request.
pub(crate) fn request(args: &[String]) -> ExitCode {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    if !matches!(words.as_slice(), ["matrix" | "table"] | ["entry", _]) {
        eprintln!("usage: assay-price matrix | entry <index> | table");
        return ExitCode::from(REFUSED);
    }
    let entries = match request_text()
        .map_err(|why| vec![why])
        .and_then(|text| entries(&text))
    {
        Ok(entries) => entries,
        Err(problems) => {
            for problem in problems {
                eprintln!("assay-price: {problem}");
            }
            return ExitCode::from(REFUSED);
        }
    };
    match words.as_slice() {
        ["matrix"] => {
            println!("{}", matrix(&entries).line());
            ExitCode::SUCCESS
        }
        ["entry", index] => {
            if let Some(e) = index.parse::<usize>().ok().and_then(|i| entries.get(i)) {
                return super::run(&e.args());
            }
            eprintln!(
                "assay-price: the request has {} entries, and no entry {index}",
                entries.len()
            );
            ExitCode::from(REFUSED)
        }
        _ => table_of(&entries),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{Asked, Clause, Priced, Unpriceable, caps, entries, matrix, rescope, table};
    use crate::alloy_jvm::adapter::Size;
    use crate::assay::alloy::{self, Head};
    use crate::assay::drive::{Computed, Provenance};
    use crate::assay::lock::{Outcome, Row};
    use crate::assay::shard;

    const DOC: &str = "# a spec\n\n```alloy\ncheck law_a {\n   all x: A | x in A\n} for 4 but 4 Int, 10 Claim\n\nrun law_a_premise {\n   some A\n}\n\ncheck law_b { no A } for 4 but 4 Int, 10 Claim\n\nrun kill_a {\n   some A\n} for 5\n   but 4 Int expect 1\n```\n";

    fn asked(command: &str, scope: &str) -> Asked {
        Asked {
            command: command.to_owned(),
            scope: Some(Clause::parse(scope).expect("a clause")),
        }
    }

    fn rescoped(texts: &[&str], command: &str, scope: &str) -> (Vec<String>, Option<String>) {
        let mut texts: Vec<Option<String>> = texts.iter().map(|t| Some((*t).to_owned())).collect();
        let written =
            rescope(&mut texts, &asked(command, scope)).expect("the command is priceable");
        (texts.into_iter().flatten().collect(), written)
    }

    #[test]
    fn an_asked_clause_replaces_one_commands_clause_and_nothing_else() {
        // `rul-a-price-never-writes-under-specs` puts the change in memory, so this is the whole of it.
        let (texts, written) = rescoped(&[DOC], "law_a", "6 but 4 Int, 10 Claim");
        let changed: Vec<(&str, &str)> = DOC
            .lines()
            .zip(texts[0].lines())
            .filter(|(a, b)| a != b)
            .collect();
        assert_eq!(
            changed,
            [("} for 4 but 4 Int, 10 Claim", "} for 6 but 4 Int, 10 Claim")]
        );
        assert_eq!(texts[0].len(), DOC.len());
        assert_eq!(written.as_deref(), Some("4 but 4 Int, 10 Claim"));
    }

    #[test]
    fn a_clause_written_across_lines_is_replaced_whole_and_its_expect_kept() {
        let (texts, written) = rescoped(&[DOC], "kill_a", "6 but 4 Int");
        assert!(
            texts[0].ends_with("} for 6 but 4 Int expect 1\n```\n"),
            "{}",
            texts[0]
        );
        assert_eq!(written.as_deref(), Some("5 but 4 Int"));
        let (texts, written) = rescoped(&[DOC], "kill_a", "5   but 4 Int");
        assert_eq!(written, None, "the written clause asked again is no change");
        assert!(
            texts[0].ends_with("} for 5 but 4 Int expect 1\n```\n"),
            "{}",
            texts[0]
        );
    }

    #[test]
    fn the_command_is_rescoped_in_whichever_text_holds_it() {
        let laws = "```alloy\ncheck law_c { no A } for 3\n```\n";
        let (texts, _) = rescoped(&[DOC, "", laws], "law_c", "4");
        assert_eq!(
            texts,
            [DOC, "", "```alloy\ncheck law_c { no A } for 4\n```\n"]
        );
    }

    #[test]
    fn a_command_that_is_unwritten_written_twice_or_unscoped_is_refused() {
        let refused = |texts: &[&str], command: &str| {
            let mut texts: Vec<Option<String>> =
                texts.iter().map(|t| Some((*t).to_owned())).collect();
            rescope(&mut texts, &asked(command, "5")).expect_err("refused")
        };
        assert_eq!(refused(&[DOC], "law_c"), Unpriceable::Unwritten);
        assert_eq!(refused(&[DOC], "law_a_premise"), Unpriceable::Unscoped);
        let twice = DOC.replace("check law_b", "check law_a");
        assert_eq!(
            refused(&[&twice], "law_a"),
            Unpriceable::WrittenMoreThanOnce(2)
        );
        assert_eq!(
            refused(&[DOC, DOC], "law_b"),
            Unpriceable::WrittenMoreThanOnce(2)
        );
        let in_prose = "law_d is a word here.\n\n```sh\n# book.sh\ncheck law_d for 3\n```\n";
        assert_eq!(refused(&[in_prose], "law_d"), Unpriceable::Unwritten);
    }

    #[test]
    fn an_asked_clause_holds_sizes_only() {
        // What could end the command, open a comment, or add a second `expect` never reaches a text.
        for bad in [
            "",
            "for 5",
            "5 expect 1",
            "5 } run x {",
            "5 -- c",
            "5 /* c */",
            "5 \"s\"",
        ] {
            assert!(Clause::parse(bad).is_err(), "{bad:?}");
        }
        let clause =
            Clause::parse("  5  but 4 Int,\t12 Claim, exactly 2 this_A' ").expect("a clause");
        assert_eq!(clause.as_str(), "5 but 4 Int, 12 Claim, exactly 2 this_A'");
        assert_eq!(Clause::parse(clause.as_str()), Ok(clause));
    }

    fn scopes(doc: &str) -> BTreeMap<(String, String), Option<String>> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assay_fixture");
        let read = |n: &str| std::fs::read_to_string(dir.join(n)).expect("the fixture reads");
        let (shared, laws) = (read("shared.assay.md"), read("shared-laws.assay.md"));
        let source = |name, text| crate::assay::Source { name, text };
        let compiled = crate::assay::compile(&crate::assay::Inputs {
            doc: source("widgets.assay.md", doc),
            shared: Some(source("shared.assay.md", &shared)),
            laws: Some(source("shared-laws.assay.md", &laws)),
            siblings: &BTreeMap::new(),
        })
        .expect("the fixture compiles");
        let mut found = BTreeMap::new();
        for (module, rendered) in &compiled.modules {
            for item in alloy::items(&rendered.text, 1) {
                if let Head::Command {
                    name: Some(label),
                    scope,
                    ..
                } = item.head()
                {
                    found.insert((module.clone(), label), scope);
                }
            }
        }
        found
    }

    #[test]
    fn a_rescoped_law_compiles_with_its_twin_at_the_asked_scope_and_nothing_else_moved() {
        // `rul-the-twin-rides-along`: an unscoped twin takes its law's clause, so it is priced at the same scope.
        let doc = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/assay_fixture/widgets.assay.md"),
        )
        .expect("the fixture reads");
        let (texts, written) = rescoped(&[&doc], "everyWobbleIsHeardWhenSpoken", "4 but 2 Int");
        assert_eq!(written.as_deref(), Some("3 but 2 Int"));
        let (before, after) = (scopes(&doc), scopes(&texts[0]));
        assert_eq!(
            before.keys().collect::<Vec<_>>(),
            after.keys().collect::<Vec<_>>()
        );
        let moved: Vec<(&str, Option<&str>)> = after
            .iter()
            .filter(|(k, v)| before.get(*k) != Some(*v))
            .map(|((_, label), scope)| (label.as_str(), scope.as_deref()))
            .collect();
        assert_eq!(
            moved,
            [
                ("everyWobbleIsHeardWhenSpoken", Some("4 but 2 Int")),
                ("everyWobbleIsHeardWhenSpoken_premise", Some("4 but 2 Int")),
            ]
        );
    }

    #[test]
    fn a_request_maps_to_one_job_per_entry_carrying_only_its_index() {
        // The matrix is all a job reads from the run, so it holds the index alone and a name to show.
        let request = r#"[
            {"spec": "specs/311-identity.assay.md", "command": "law_sparing_is_sound", "scope": "5  but 4 Int, 12 Claim"},
            {"spec": "specs/311w-identity.tests.assay.md", "command": "laws.kill_x", "caps": {"cpu": 9000}}
        ]"#;
        let found = entries(request).expect("a valid request");
        assert_eq!(
            matrix(&found).line(),
            r#"[{"index": 0, "name": "311-identity law_sparing_is_sound at 5 but 4 Int, 12 Claim"}, {"index": 1, "name": "311w-identity.tests laws.kill_x under --cpu 9000"}]"#
        );
        assert_eq!(
            entries(request),
            Ok(found.clone()),
            "the same request, the same entries"
        );
        let args = found[1].args();
        assert_eq!(args[..2], ["--price", "laws.kill_x"]);
        assert!(
            args[2].ends_with("311w-identity.tests.assay.md"),
            "{}",
            args[2]
        );
        assert_eq!(
            args[3..],
            [
                "--",
                "--batch-timeout",
                "18000",
                "--children",
                "1",
                "--cpu",
                "9000"
            ]
        );
        let effective = caps(&found[1].cap_args()).expect("caps");
        assert_eq!(
            (
                effective.budget.cpu_s,
                effective.budget.wall_s,
                effective.batch_s,
                effective.children
            ),
            (9000, 18_000, Some(18_000), Some(1))
        );
    }

    #[test]
    fn a_request_that_one_hosted_job_cannot_hold_or_that_names_nothing_priceable_is_refused() {
        let refused = |entry: &str| {
            entries(&format!("[{entry}]"))
                .expect_err("refused")
                .join("\n")
        };
        let spec = r#""spec": "specs/w.assay.md", "command": "law_a""#;
        for (entry, why) in [
            (
                format!(r#"{{{spec}, "caps": {{"cpu": 10000}}}}"#),
                "past the 18000s",
            ),
            (
                format!(r#"{{{spec}, "caps": {{"timeout": 20000}}}}"#),
                "past the 18000s",
            ),
            (
                format!(r#"{{{spec}, "caps": {{"heap": 16384}}}}"#),
                "past the 12288 MB",
            ),
            (
                format!(r#"{{{spec}, "caps": {{"procs": 4}}}}"#),
                "caps `procs`",
            ),
            (
                format!(r#"{{{spec}, "caps": {{"cpu": -1}}}}"#),
                "takes a number",
            ),
            (
                format!(r#"{{{spec}, "scope": "for 5"}}"#),
                "without its `for`",
            ),
            (format!(r#"{{{spec}, "tier": "hot"}}"#), "names `tier`"),
            (
                r#"{"spec": "specs/shared.assay.md", "command": "a"}"#.to_owned(),
                "no repository-relative",
            ),
            (
                r#"{"spec": "../w.assay.md", "command": "a"}"#.to_owned(),
                "no repository-relative",
            ),
            (
                r#"{"spec": "specs/w.md", "command": "a"}"#.to_owned(),
                "no repository-relative",
            ),
            (
                r#"{"spec": "specs/w.assay.md", "command": "a.b.c"}"#.to_owned(),
                "no [module.]command",
            ),
            (
                r#"{"spec": "specs/w.assay.md"}"#.to_owned(),
                "names no command",
            ),
        ] {
            let got = refused(&entry);
            assert!(
                got.starts_with("entry 0 ") && got.contains(why),
                "{entry}: {got}"
            );
        }
        let good = format!("{{{spec}}}");
        let two = entries(&format!("[{{}}, {good}, {{\"spec\": 1}}]")).expect_err("refused");
        assert_eq!(two.len(), 2, "every bad entry is named: {two:?}");
        assert!(
            two[0].starts_with("entry 0 ") && two[1].starts_with("entry 2 "),
            "{two:?}"
        );
        assert!(entries("[]").is_err() && entries("{}").is_err());
    }

    fn priced() -> Priced {
        let row = |name: &str, kind: &str, result, size| Row {
            module: "laws".to_owned(),
            name: name.to_owned(),
            kind: kind.to_owned(),
            scope: "5 but 4 int, 12 Claim".to_owned(),
            result,
            phase: None,
            budget: Some(7200),
            heap: None,
            size,
            key: Some(format!("key of {name}")),
            message: None,
        };
        let measured = |row, wall_ms, translation_ms, search_ms| Computed {
            row,
            provenance: Provenance::Fresh,
            wall_ms: Some(wall_ms),
            translation_ms,
            search_ms,
            note: None,
            index: 0,
            expects: None,
            platform: "linux".to_owned(),
            solver_build: "local-release glucose@85b73c4 alloy@59ba203".to_owned(),
        };
        let size = Size {
            primary_vars: 4327,
            vars: 9,
            clauses: 577_312,
        };
        let mut law = measured(
            row("law_a", "check", Outcome::NoCounterexample, Some(size)),
            461_000,
            Some(61_000),
            Some(400_000),
        );
        law.expects = Some(0);
        let mut twin = measured(
            row("law_a_premise", "run", Outcome::Timeout, None),
            14_400_000,
            Some(1200),
            None,
        );
        twin.row.phase = Some("solving".to_owned());
        Priced {
            spec: "specs/w.assay.md".to_owned(),
            asked: asked("law_a", "5 but 4 Int, 12 Claim"),
            written: Some("6 but 4 Int".to_owned()),
            commit: "0123456789abcdef0123".to_owned(),
            caps: caps(&[]).expect("the official caps"),
            rows: vec![law, twin],
        }
    }

    #[test]
    fn the_table_renders_one_line_per_measured_row_and_one_per_entry_without_a_price() {
        // The table is the human's whole view of a run; a missing entry must show, never vanish.
        let missing = [(
            "specs/v.assay.md".to_owned(),
            Asked {
                command: "laws.kill_b".to_owned(),
                scope: None,
            },
        )];
        let caps = "7200s cpu, 14400s wall, 4096 MB | linux | local-release glucose@85b73c4 alloy@59ba203 | 0123456789ab";
        let want = [
            "| spec | command | scope | written | result | expect | phase | translation | search | wall | clauses | primary vars | caps | platform | solver | commit |".to_owned(),
            "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |".to_owned(),
            format!("| w | laws.law_a | 5 but 4 int, 12 Claim | 6 but 4 Int | no-counterexample | 0 |  | 1m01s | 6m40s | 7m41s | 577312 | 4327 | {caps} |"),
            format!("| w | laws.law_a_premise | 5 but 4 int, 12 Claim | 6 but 4 Int | timeout |  | solving | 1.2s |  | 4h00m00s |  |  | {caps} |"),
            "| v | laws.kill_b |  |  | no result |  |  |  |  |  |  |  |  |  |  |  |".to_owned(),
        ];
        assert_eq!(
            table(&[priced()], &missing),
            format!("{}\n", want.join("\n"))
        );
    }

    #[test]
    fn a_price_file_reads_back_and_the_merge_cannot_take_it_for_a_partial() {
        // `rul-a-price-never-reaches-a-lock`: a price named as a partial and put among partials is refused.
        let text = priced().render();
        assert_eq!(Priced::parse(&text), Some(priced()));
        assert_eq!(shard::parse(&text), None);
        let found = [(
            shard::file_name("w", shard::Share { index: 0, count: 1 }),
            shard::parse(&text),
        )];
        let checkout = shard::Checkout {
            stem: "w",
            commit: "0123456789abcdef0123",
            jar: "jar",
            adapter: "adapter",
            options: &[],
            commands: &[],
        };
        let refusal = shard::verify(&checkout, &found)
            .expect_err("refused")
            .join("\n");
        assert!(
            refusal.contains("is not a partial assay can read"),
            "{refusal}"
        );
    }
}
