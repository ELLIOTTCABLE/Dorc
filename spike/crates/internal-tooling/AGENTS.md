repo plumbing behind `mise run`; nothing depends on this crate.

- `exclusive` is re-entrant via one inherited env var; `:held` twins bypass it, on purpose

## assay
assay lives here: its design is `Research/notes/30Y`, the praxis for writing against it `Research/plans/30Z`.

- assay knows shell and nothing about dorc; avoid teaching it a dorc-aware lint or default
- it reads alloy only as far as sig heads and binders; alloy itself does the rest
- the lock holds results; a set of reds the committed lock already records (with no new ones) is a pass
- a solving pass's JSON report goes to a file (`assay/report.rs`) and stdout carries only the summary that names it; the non-solving modes keep the JSON on stdout; whatever a pass says about itself is a `tracing` event under the subscriber `assay/progress.rs` installs on stderr, and `--quiet` is that subscriber's level filter and silences only that
- `--write` locks committed text only (`assay/commit.rs`): the document, the shared halves, and every document it opens through any chain must match `HEAD`, and the header records that commit
- the lock row carries only what a judgement reads; platform, solver build, and timings go in the `<stem>.measured.json` sidecar (`assay/measured.rs`), and nothing that judges, keys, caches, or replays reads the sidecar: only the shard planner does
- the shard plan (`assay/shard.rs`) is a pure function of committed input: the commands in queue order, the committed lock, the committed sidecar, the count, and the stem; never a clock, a machine, or an unordered iteration
- a shard never judges or writes the lock; the merge refuses any gap (a missing shard is never `not-run`), then reuses the one judging and writing path an unsharded official pass uses, and builds no solver
- a price (`assay/price.rs`) judges nothing and reaches no lock, sidecar, partial, or ordinary out directory: its file is a kind of its own, its modules compile into `<stem>.price/`, and an asked clause replaces the written one in memory only, never under `specs/`
- a measured row's times are structured values (`wall_ms`, and `translation_ms` and `search_ms` split at the child's `translated` event); never read a number out of a progress line or a human-formatted duration
