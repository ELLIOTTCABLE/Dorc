//! Internal repo tooling — NOT part of Dorc. Subcommand dispatch; see `Cargo.toml`.
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a developer-facing task runner's output IS its product"
)]

use std::process::ExitCode;

mod alloy_jvm;
mod arrangement_census;
mod assay;
mod bless;
mod corpus;
mod coverage;
mod docids;
mod doctor;
mod exclusive;
mod fmt_detached;
mod gate_floor;
mod hook_selftest;
mod json;
mod livetest;
mod posix_script;
mod precommit_gate;
mod preflight;
mod prose_census;
mod sha256;
mod slug_near;
mod slugs;
mod step_globs;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        // Every battery always runs, and the worst verdict wins: each guards a hook failure the
        // others cannot see, so stopping at the first would hide the rest of the answer.
        Some("hook-selftest") => ExitCode::from(
            hook_selftest::run()
                .max(step_globs::run())
                .max(precommit_gate::run()),
        ),
        Some("coverage") => coverage::run(args.get(1..).unwrap_or_default()),
        Some("prose-census") => prose_census::run(),
        Some("arrangement-census") => arrangement_census::run(),
        Some("bless") => bless::run(args.get(1..).unwrap_or_default()),
        Some("livetest") => livetest::run(args.get(1..).unwrap_or_default()),
        Some("baselines") => livetest::baselines(args.get(1..).unwrap_or_default()),
        Some("preflight") => preflight::run(args.get(1..).unwrap_or_default()),
        Some("gate-floor") => gate_floor::run(args.get(1..).unwrap_or_default()),
        Some("fmt-detached") => fmt_detached::run(args.get(1..).unwrap_or_default()),
        Some("docids") => docids::run(args.get(1..).unwrap_or_default()),
        Some("slugs") => slugs::run(args.get(1..).unwrap_or_default()),
        Some("doctor") => doctor::run(args.get(1..).unwrap_or_default()),
        Some("alloy") => alloy_jvm::runner::run(args.get(1..).unwrap_or_default()),
        Some("assay") => assay::run(args.get(1..).unwrap_or_default()),
        Some("assay-price") => assay::price::request(args.get(1..).unwrap_or_default()),
        Some("exclusive") => exclusive::run(args.get(1..).unwrap_or_default()),
        // The rendered inventory only; the GATE is `xfail_census_is_coherent` in the lib, and this
        // shares its one renderer rather than re-deriving the screen.
        Some("xfail-census") => {
            print!("{}", dorc_testbed::xfail::census_report());
            ExitCode::SUCCESS
        }
        other => {
            eprintln!(
                "internal-tooling: unknown task {:?}",
                other.unwrap_or("<none>")
            );
            eprintln!(
                "tasks: hook-selftest, prose-census, coverage, bless, livetest, baselines, \
                 preflight, gate-floor, doctor, xfail-census, fmt-detached, docids, slugs, assay, \
                 assay-price, exclusive"
            );
            ExitCode::from(2)
        }
    }
}
