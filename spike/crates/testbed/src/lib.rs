//! The suite's shared substrate — NOT part of Dorc. See `Cargo.toml` for the charter.
//!
//! Dependency-free (std only) and sited below `cli`, so both `harness = false` runners, the loom
//! driver, and product-crate tests all reach it. [`seam_vars`] is the seam-variable vocabulary (the
//! `DORC_SEED`/`DORC_SEAM_*` names; `cli::seam` owns the parser and imports these). [`run_seed`] is
//! the ONE run-seed seat — "what is this run's seed", drawn once, printed and named the same way
//! everywhere. [`xfail`] is the workspace's ONE xfail-pin seat and its census
//! (`spike/AGENTS.md xfail-pins-ride-one-seat`); it and [`repo_root`] sit here so every crate can
//! dev-depend one seat and a second copy cannot silently rot.

use std::path::{Path, PathBuf};

pub mod run_seed;
pub mod seam_vars;
pub mod xfail;

/// The worktree root, from this crate's compile-time location (`<root>/spike/crates/…`).
///
/// The one answer to "where is the repo", for the reason [`run_seed`] is the one answer about seeds:
/// [`xfail`]'s corpus walk resolves from it, and the shared test substrate is where it belongs so no
/// consumer re-derives it.
#[must_use]
pub fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .unwrap_or(Path::new("."))
}

/// The system temp root, spelled as a spawned child's `getcwd` will report it.
///
/// Load matching is lexical (`core::loadpath`), so a scratch dir named through a symlink (macOS's
/// `/var` → `/private/var`) hands `dorc` absolute operands that stop matching what its own cwd
/// resolves. Windows keeps `temp_dir` as given: `canonicalize` there answers a `\\?\` verbatim path.
///
/// # Panics
/// When the temp root cannot be canonicalized — a silently unresolved spelling is the bug this
/// exists to prevent.
#[must_use]
#[expect(
    clippy::panic,
    reason = "test substrate: an uncanonicalizable temp root must stop the run, not fall back"
)]
pub fn temp_root() -> PathBuf {
    let temp = std::env::temp_dir();
    if cfg!(unix) {
        std::fs::canonicalize(&temp).unwrap_or_else(|error| {
            panic!("canonicalize the temp root {}: {error}", temp.display())
        })
    } else {
        temp
    }
}
