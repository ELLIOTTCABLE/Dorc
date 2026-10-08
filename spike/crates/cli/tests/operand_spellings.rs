//! Absolute and relative operand spellings through the real binary: a real `getcwd`, real disk
//! reads, and a `.` dependency deduplicated against its pre-source.
//!
//! The kernels pin absolute spellings as pure functions (`core::loadpath`, `funcenv::ScriptSpellings`,
//! `cli::snapshot`); only a spawned process pairs them with the cwd the OS reports.

#![expect(
    clippy::expect_used,
    reason = "the fixture helpers sit beside the cases, where the in-tests allowance does not reach them"
)]

use std::path::{Path, PathBuf};
use std::process::Command;

mod sandbox;

use sandbox::ProfileSandbox;

const DELTA_BOOK: &str = "delta sync a.conf\n";

const COMMON_ORACLE: &str = "# dorc-lang/v0.2
sm_common_check() {
   common cmp -- \"$1\"
}

sm_common_loaded='sm.common/v1'
";

const DELTA_ORACLE: &str = "# dorc-lang/v0.2
if [ \"${sm_common_loaded-}\" != 'sm.common/v1' ]; then
   . ./common.oracle.sh
fi

delta__is_converged() {
   sm_common_check \"$2\"
}
";

const DOLLAR_ZERO_BOOK: &str = ". \"${0%/*}/hork.oracle.sh\"
hork tune web
";

const HORK_ORACLE: &str = "# dorc-lang/v0.2
hork__is_converged() {
   case ${1-} in
   tune) hork status --tuned -- \"${2-}\" ;;
   *) return 2 ;;
   esac
}
";

/// A scratch directory under the `getcwd`-spelled temp root, removed on drop.
struct Scratch {
    path: PathBuf,
}

impl Scratch {
    fn new(tag: &str) -> Self {
        let path = dorc_testbed::temp_root().join(format!(
            "dorc-operand-spellings-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a scratch directory");
        Self { path }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn write_files(dir: &Path, files: &[(&str, &str)]) {
    for (name, text) in files {
        std::fs::write(dir.join(name), text).expect("write a fixture file");
    }
}

fn write_delta_fixture(dir: &Path) {
    write_files(
        dir,
        &[
            ("book.sh", DELTA_BOOK),
            ("common.oracle.sh", COMMON_ORACLE),
            ("delta.oracle.sh", DELTA_ORACLE),
        ],
    );
}

fn delta_operands(spell: impl Fn(&str) -> String) -> Vec<String> {
    vec![
        format!("--book={}", spell("book.sh")),
        "--pre-source".to_owned(),
        spell("common.oracle.sh"),
        "--pre-source".to_owned(),
        spell("delta.oracle.sh"),
    ]
}

fn under(dir: &Path) -> impl Fn(&str) -> String + '_ {
    move |name| dir.join(name).display().to_string()
}

/// One `dorc probe` in a scrubbed harness, standing in `at`; its stdout and whether it exited 0.
fn probe(sandbox: &ProfileSandbox, at: &Path, operands: &[String]) -> (String, bool) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_dorc-harness"));
    command.current_dir(at);
    sandbox::scrub_harness_env(&mut command, sandbox.root());
    for (name, value) in dorc_loom::runner_seams::value_seam_pairs(0) {
        command.env(name, value);
    }
    let out = command
        .arg("probe")
        .args(operands)
        .output()
        .expect("the built harness runs");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        out.status.success(),
    )
}

fn ships_a_call_to(probe: &str, check: &str) -> bool {
    let call = format!("{check} ");
    probe.lines().any(|line| line.starts_with(&call))
}

/// An absolute pre-source and the relative `.` that reaches it name ONE file, so the probe is the
/// relative spelling's byte for byte — the property every absolute-operand invocation relies on.
#[test]
fn an_absolute_pre_source_and_a_relative_dot_name_one_file() {
    let sandbox = ProfileSandbox::new("operand-spellings-pre-source");
    let scratch = Scratch::new("pre-source");
    write_delta_fixture(&scratch.path);

    let relative = probe(&sandbox, &scratch.path, &delta_operands(str::to_owned));
    let absolute = probe(
        &sandbox,
        &scratch.path,
        &delta_operands(under(&scratch.path)),
    );

    assert!(relative.1, "the relative probe must complete");
    assert!(
        ships_a_call_to(&relative.0, "delta__is_converged"),
        "non-vacuity: delta's vouch composes only when its dependency is recognized; got:\n{}",
        relative.0
    );
    assert_eq!(absolute, relative);
}

/// An absolute `--book` resolves a `${0%/*}`-relative load to the same file the relative spelling
/// does, so the oracle it reaches still vouches for the book's site.
#[test]
fn an_absolute_book_resolves_its_dollar_zero_relative_load() {
    let sandbox = ProfileSandbox::new("operand-spellings-dollar-zero");
    let scratch = Scratch::new("dollar-zero");
    write_files(
        &scratch.path,
        &[
            ("book.sh", DOLLAR_ZERO_BOOK),
            ("hork.oracle.sh", HORK_ORACLE),
        ],
    );

    let relative = probe(&sandbox, &scratch.path, &["--book=book.sh".to_owned()]);
    let absolute = probe(
        &sandbox,
        &scratch.path,
        &[format!("--book={}", scratch.path.join("book.sh").display())],
    );

    assert!(relative.1, "the relative probe must complete");
    assert!(
        ships_a_call_to(&relative.0, "hork__is_converged"),
        "non-vacuity: the `$0`-relative oracle must reach the site; got:\n{}",
        relative.0
    );
    assert_eq!(absolute, relative);
}

/// Unix only: a symlinked directory needs no privileges, and `getcwd` reads it back physical.
#[cfg(unix)]
mod on_unix {
    use super::{
        Scratch, delta_operands, probe, sandbox, ships_a_call_to, under, write_delta_fixture,
    };

    /// Absolute operands spelled THROUGH a symlinked directory, from a cwd entered through it: the
    /// macOS-CI corner. The intended behaviour is undecided, so the target is pinned, not asserted.
    #[test]
    fn an_absolute_operand_through_a_symlinked_directory_composes_like_its_relative_spelling() {
        let sandbox = sandbox::ProfileSandbox::new("operand-spellings-symlink");
        let scratch = Scratch::new("symlink");
        let real = scratch.path.join("real");
        let link = scratch.path.join("link");
        std::fs::create_dir(&real).expect("the real directory");
        std::os::unix::fs::symlink(&real, &link).expect("the symlinked directory");
        write_delta_fixture(&real);
        assert_ne!(
            std::fs::canonicalize(&link).expect("the link resolves"),
            link,
            "the symlinked spelling must differ from the physical one"
        );

        let relative = probe(&sandbox, &link, &delta_operands(str::to_owned));
        let through_link = probe(&sandbox, &link, &delta_operands(under(&link)));
        assert!(
            relative.1 && ships_a_call_to(&relative.0, "delta__is_converged"),
            "the reference probe must ship delta's check; got:\n{}",
            relative.0
        );

        dorc_testbed::xfail::xfail_until(
            "p-x-symlinked-spelling-recognizes-its-dependency",
            || {
                assert_eq!(through_link, relative);
            },
        );
    }
}
