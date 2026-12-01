//! `<stem>.measured.json`, beside the lock: where, with which glucose, and how long each row took
//! the last time an official pass measured it, so the lock carries only what judging reads and
//! changes only when a result does. Only an official `--write` writes it, and only the shard plan
//! reads it.

use super::drive::{Computed, Provenance};
use super::lock::Row;
use crate::json::{Json, Value};

pub(super) const SUFFIX: &str = ".measured.json";
const SCHEMA: u64 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Record {
    pub(super) module: String,
    pub(super) name: String,
    pub(super) platform: String,
    /// Which glucose solved it (`jar-bundled`, or the pinned build's identifier).
    pub(super) solver_build: String,
    pub(super) wall_ms: Option<u64>,
    pub(super) translation_ms: Option<u64>,
    pub(super) search_ms: Option<u64>,
}

/// What built the measurements: the commit, and the digests a key already hashes, kept here so a
/// reader of the timings need not reconstruct them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Header {
    pub(super) commit: Option<String>,
    pub(super) jar: Option<String>,
    pub(super) adapter: Option<String>,
    pub(super) solver: String,
}

pub(super) fn render(header: &Header, records: &[Record]) -> String {
    let opt = |s: Option<&String>| s.map_or(Json::Null, Json::str);
    let head = Json::obj([
        ("measured", Json::Num(SCHEMA)),
        ("commit", opt(header.commit.as_ref())),
        ("jar", opt(header.jar.as_ref())),
        ("adapter", opt(header.adapter.as_ref())),
        ("solver", Json::str(&header.solver)),
    ]);
    let mut lines = vec![format!("  {}", head.line())];
    for r in records {
        let mut fields = vec![
            ("module".to_owned(), Json::str(&r.module)),
            ("name".to_owned(), Json::str(&r.name)),
            ("platform".to_owned(), Json::str(&r.platform)),
            ("solver_build".to_owned(), Json::str(&r.solver_build)),
        ];
        for (key, ms) in [
            ("wall_ms", r.wall_ms),
            ("translation_ms", r.translation_ms),
            ("search_ms", r.search_ms),
        ] {
            fields.extend(ms.map(|ms| (key.to_owned(), Json::Num(ms))));
        }
        lines.push(format!("  {}", Json::Obj(fields).line()));
    }
    format!("[\n{}\n]\n", lines.join(",\n"))
}

/// The records of a file this module wrote; anything else reads as none, since the file only
/// ever steers a plan's balance.
pub(super) fn parse(text: &str) -> Vec<Record> {
    let Some(Value::Arr(items)) = Value::parse(text) else {
        return Vec::new();
    };
    items
        .iter()
        .filter(|v| v.get("measured").is_none())
        .filter_map(|v| {
            Some(Record {
                module: v.str("module")?.to_owned(),
                name: v.str("name")?.to_owned(),
                platform: v.str("platform")?.to_owned(),
                solver_build: v.str("solver_build")?.to_owned(),
                wall_ms: v.u64("wall_ms"),
                translation_ms: v.u64("translation_ms"),
                search_ms: v.u64("search_ms"),
            })
        })
        .collect()
}

/// The records an official `--write` leaves: one per row of the lock it wrote, this pass's own
/// for a row it solved, even where the lock kept an older definite result (how long it took now
/// is the better guess at next time), and the previous record otherwise.
pub(super) fn next(previous: &[Record], computed: &[Computed], written: &[Row]) -> Vec<Record> {
    written
        .iter()
        .filter_map(|row| {
            let fresh = computed.iter().find(|c| {
                c.provenance == Provenance::Fresh
                    && c.row.module == row.module
                    && c.row.name == row.name
            });
            match fresh {
                Some(c) => Some(Record {
                    module: row.module.clone(),
                    name: row.name.clone(),
                    platform: c.platform.clone(),
                    solver_build: c.solver_build.clone(),
                    wall_ms: c.wall_ms,
                    translation_ms: c.translation_ms,
                    search_ms: c.search_ms,
                }),
                None => previous
                    .iter()
                    .find(|r| r.module == row.module && r.name == row.name)
                    .cloned(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Header, Record, next, parse, render};
    use crate::assay::drive::{Computed, Provenance};
    use crate::assay::lock::{self, Outcome, Row, Standing, judge};

    const BUILT: &str = "local-release glucose@85b73c4 alloy@59ba203";

    fn row(name: &str, result: Outcome) -> Row {
        Row {
            module: "laws".to_owned(),
            name: name.to_owned(),
            kind: "check".to_owned(),
            scope: "4".to_owned(),
            result,
            phase: None,
            budget: Some(7200),
            heap: None,
            size: None,
            key: Some(format!("key of {name}")),
            message: None,
        }
    }

    fn computed(row: Row, provenance: Provenance, wall_ms: u64) -> Computed {
        Computed {
            row,
            provenance,
            wall_ms: Some(wall_ms),
            translation_ms: Some(wall_ms / 4),
            search_ms: Some(wall_ms / 2),
            note: None,
            index: 0,
            expects: None,
            platform: "linux".to_owned(),
            solver_build: BUILT.to_owned(),
        }
    }

    fn record(name: &str, platform: &str, wall_ms: u64) -> Record {
        Record {
            module: "laws".to_owned(),
            name: name.to_owned(),
            platform: platform.to_owned(),
            solver_build: "jar-bundled".to_owned(),
            wall_ms: Some(wall_ms),
            translation_ms: None,
            search_ms: None,
        }
    }

    #[test]
    fn a_record_is_the_latest_solve_of_each_row_the_lock_holds() {
        // Pins what the shard plan weighs by: the last time a row was solved, never a row the pass
        // did not solve and never a row the lock dropped.
        let previous = vec![
            record("solved", "windows", 10),
            record("unrun", "windows", 20),
            record("kept", "windows", 30),
            record("gone", "windows", 40),
        ];
        let solved = row("solved", Outcome::NoCounterexample);
        let unrun = row("unrun", Outcome::NotRun);
        let kept = row("kept", Outcome::NoCounterexample);
        let fresh = row("fresh", Outcome::Unsat);
        let computed = vec![
            computed(solved.clone(), Provenance::Fresh, 100),
            computed(unrun.clone(), Provenance::Unrun, 0),
            computed(row("kept", Outcome::Timeout), Provenance::Fresh, 300),
            computed(fresh.clone(), Provenance::Fresh, 500),
        ];
        let written = vec![solved, unrun, kept, fresh];
        let got: Vec<(String, String, Option<u64>)> = next(&previous, &computed, &written)
            .into_iter()
            .map(|r| (r.name, r.platform, r.wall_ms))
            .collect();
        let want = [
            ("solved", "linux", Some(100)),
            ("unrun", "windows", Some(20)),
            ("kept", "linux", Some(300)),
            ("fresh", "linux", Some(500)),
        ];
        assert_eq!(got, want.map(|(n, p, w)| (n.to_owned(), p.to_owned(), w)));
    }

    #[test]
    fn the_glucose_build_is_recorded_and_never_decides_a_standing() {
        // A lock written by CI with a locally built glucose must judge the same on a machine that
        // solved with the jar's own: which glucose solved a row is recorded here, and the row the
        // lock holds and judging reads has no seat for it.
        let ci = row("k", Outcome::NoCounterexample);
        let here = computed(ci.clone(), Provenance::Fresh, 100);
        assert_eq!(judge(Some(&ci), &here.row), Standing::Green);
        let mut capped = here.row.clone();
        capped.result = Outcome::Timeout;
        assert_eq!(judge(Some(&ci), &capped), Standing::Carried);
        let lock_text = lock::render(std::slice::from_ref(&here.row), None);
        assert!(
            !lock_text.contains("solver_build") && !lock_text.contains("platform"),
            "{lock_text}"
        );
        let records = next(
            &[],
            std::slice::from_ref(&here),
            std::slice::from_ref(&here.row),
        );
        let header = Header {
            commit: None,
            jar: None,
            adapter: None,
            solver: "glucose".to_owned(),
        };
        let text = render(&header, &records);
        assert!(
            text.contains(&format!(
                r#""platform": "linux", "solver_build": "{BUILT}""#
            )),
            "{text}"
        );
        assert_eq!(parse(&text), records);
    }

    #[test]
    fn the_file_round_trips_and_anything_else_reads_as_no_records() {
        // Pins that a damaged file costs balance only, never a pass.
        let header = Header {
            commit: Some("c0ffee".to_owned()),
            jar: None,
            adapter: Some("adapter".to_owned()),
            solver: "glucose".to_owned(),
        };
        let records = vec![record("a", "linux", 7), record("b", "windows", 9)];
        assert_eq!(parse(&render(&header, &records)), records);
        assert!(parse("{not json").is_empty());
    }
}
