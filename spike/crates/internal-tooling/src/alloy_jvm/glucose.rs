//! TEMPORARY, until AlloyTools/org.alloytools.alloy#352 reaches the pinned Alloy jar: that jar's
//! Linux and macOS glucose libraries are built without optimisation and solve several times slower
//! than its Windows one. On those two platforms this builds glucose from pinned source with the
//! compiler the root `mise.toml` pins, caches the library under the target directory, and proves
//! the JVM loads it before anything is solved. Delete this module, its callers, and the `zig` pin
//! once the jar carries optimised libraries.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Instant;

use super::Jvm;
use super::adapter::{Adapter, Ask, Budget, Machine, Solved};
use crate::sha256::{self, Sha256};

/// What a lock row records when this build solved it: the pinned revisions and how it was built,
/// never the compiler or the machine, so honest locks from different machines read the same.
pub(crate) const BUILT: &str = "local-release glucose@85b73c4 alloy@59ba203";
/// What a lock row records when the jar's own glucose solved it.
pub(crate) const BUNDLED: &str = "jar-bundled";

/// Set by the task that runs a pass, never sniffed from the environment's other variables.
const POLICY_ENV: &str = "ALLOY_GLUCOSE";

struct Source {
    base: &'static str,
    /// Where a file lands under the source directory: kept under `repo/` with its path, the
    /// layout Alloy's own build gives glucose, or flattened to its name.
    keep_paths: bool,
    /// `sha256sum`'s own format: the digest, two spaces, the path under `base`.
    sums: &'static str,
}

impl Source {
    fn files(&self) -> impl Iterator<Item = (&'static str, &'static str)> {
        self.sums
            .lines()
            .filter_map(|l| l.split_once("  "))
            .map(|(sum, path)| (path, sum))
    }
}

// The glucose fork Alloy's own build clones, and Alloy's JNI glue as of the jar's `v6.2.0` tag.
// The raw files at a commit are byte-stable, which a generated archive is not promised to be.
const SOURCES: [Source; 2] = [
    Source {
        base: "https://raw.githubusercontent.com/AlloyTools/glucose/85b73c456c53f1daf3cb2571ed4cd18cda7f5756/",
        keep_paths: true,
        sums: "\
a3cdb0b00a1c843d469dc2a38b755140b5b2a7c41ac88dda5efc5e20cfd78ac2  core/BoundedQueue.h
a8139dc66df02e26dc23e73192da1be14801a75b8e4e072aef0b359c3629f308  core/Constants.h
3aa567c1d9c89dc37cb388be3f803b7772265a0b65b76a52ba57de3602377822  core/Solver.cc
cb987738b5107eb43442701381ef615f39a84eaf7b22afed7bdccff3a7b37ad2  core/Solver.h
77d0d8074be417de62fdfadbd5e4ce95ff037d74df8cd8e87f84725d6b3f4582  core/SolverStats.h
662fd163f691684e3fee72345a21b5a786d7e60a337932ac7762bbbc1313201d  core/SolverTypes.h
3ebaba725c2d5ba091551e55b53ffc6a96f464ca90865ed2461d43d557a42de0  core/lcm.cc
49ab69ea7a78b3de72b39a0b7cec701b71932e7b81f35a07cb017d6da1a252f1  mtl/Alg.h
d4e4ad590e1894f18202cdae686dd3157ef4145f7cbea1d684a584c85b1ca514  mtl/Alloc.h
1f1985fe241fd94db657580f846ef331e4a97cd923c33295750f4c311986d652  mtl/Clone.h
a128408001207a7d1457526970ce048d36ce75bc723b5c697ccbf2fe82e0d4a3  mtl/Heap.h
46a76ee1625016ecb755ce6efa9a86f59eee8c4f09b4907c996bcfe0d303ea3c  mtl/IntTypes.h
ac4a7a8f14b275af76f09701a59ec9583091725561fab118c65f0a63aa796a5a  mtl/Map.h
99899d24c09bafba87eb3c7d954c67c07a433add98c7d26203a31107a8d1d442  mtl/Queue.h
7187db72f0043443e1d698febf1a7b13a51f0e35b1eea50410d5320e52b7959a  mtl/Sort.h
359fba7c7d65dcf526b406123b1758c621af1c95673c59e2710c0682c9b7e046  mtl/Vec.h
1fa650bb6f2444b0e669bc68cb45944e2f9f49b0febd13d28db95c2109738a78  mtl/XAlloc.h
e179382c64c0e5f625797af195a1e968a218dbcf1de7cb50fafb3a866014da7f  simp/SimpSolver.cc
74e26d2d276fe3c22b3fe85e0368279d33158d27472525b5f378324c6800377d  simp/SimpSolver.h
2f28a4f76ad7642e3777c44baeb663aff65b3b10093b0e5ae16b38098b546be7  utils/Options.cc
9b23350836075652a31ea3db24cb689f639580213d9e8ba7c733b5a380d83b27  utils/Options.h
9d11a65aff805a86460360eb741f76ccf37cf8bc4ba701e157bedb6fd0381c64  utils/ParseUtils.h
a9b6cb63c24967c2d7c97d30817bada47b51629b219fcab59a421b1af83e079b  utils/System.cc
5c6293f9d68a9ebc6b8094e46e9e26eccddfb0f9c3982e068cd09f64e4bf7dc5  utils/System.h
",
    },
    Source {
        base: "https://raw.githubusercontent.com/AlloyTools/org.alloytools.alloy/59ba2033993449d483d54acad0e11a7bbf20354f/org.alloytools.pardinus.native/",
        keep_paths: false,
        sums: "\
07376be569101f2736d6b2a06e0f8ab346cf5fcf8fb99f29deb1137118dc8495  native-code/glucose/Glucose.cpp
58870548a0bbf8946658b8287eaca6002a05b906ed85905e9665e42aa57729c3  src/main/java/org/alloytools/solvers/natv/glucose/Glucose.java
",
    },
];

/// The translation units, in Alloy's own build's set: every glucose `.cc` but the two mains.
const UNITS: [&str; 6] = [
    "Glucose.cpp",
    "repo/core/Solver.cc",
    "repo/core/lcm.cc",
    "repo/utils/Options.cc",
    "repo/utils/System.cc",
    "repo/simp/SimpSolver.cc",
];

/// Release mode: optimised, assertions off.
const FLAGS: [&str; 6] = ["-std=c++11", "-O3", "-DNDEBUG", "-fPIC", "-shared", "-w"];

/// Only `ParseUtils.h`'s gzip reader names zlib, and the library never parses a file, so a
/// declaration stands in and no zlib headers are needed.
const ZLIB_STAND_IN: &str =
    "typedef void *gzFile;\nint gzread(gzFile file, void *buf, unsigned len);\n";

/// The JDK's own HTTP client, run from source by the pinned JDK, so fetching needs nothing the
/// usual setup does not install.
const FETCHER: &str = r#"import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;

public class Fetch {
   public static void main(String[] args) throws Exception {
      HttpClient http = HttpClient.newBuilder().followRedirects(HttpClient.Redirect.NORMAL).connectTimeout(Duration.ofSeconds(30)).build();
      Path dir = Path.of(args[0]);
      for (int i = 1; i + 1 < args.length; i += 2) {
         Path to = dir.resolve(args[i + 1]);
         Files.createDirectories(to.getParent());
         HttpRequest get = HttpRequest.newBuilder(URI.create(args[i])).timeout(Duration.ofSeconds(60)).build();
         HttpResponse<Path> r = http.send(get, HttpResponse.BodyHandlers.ofFile(to));
         if (r.statusCode() != 200) {
            System.err.println(args[i] + ": HTTP " + r.statusCode());
            System.exit(1);
         }
      }
   }
}
"#;

const PROBE: &str = "module glucose_probe\nsig A {}\nrun { some A } for 2\n";

/// Why the built library is not in use, each naming what to do about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Unavailable {
    NoCompiler(String),
    Fetch(String),
    Build(String),
    Load(String),
}

impl std::fmt::Display for Unavailable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoCompiler(why) => write!(
                f,
                "the C++ compiler the root mise.toml pins (zig) is not installed; run `mise install` ({why})"
            ),
            Self::Fetch(why) => write!(f, "fetching glucose's pinned source failed: {why}"),
            Self::Build(why) => write!(f, "building glucose failed: {why}"),
            Self::Load(why) => write!(
                f,
                "the JVM did not load the glucose this machine built: {why}"
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Policy {
    Prefer,
    Require,
}

pub(crate) fn policy() -> Result<Policy, String> {
    policy_from(std::env::var(POLICY_ENV).ok().as_deref())
}

fn policy_from(value: Option<&str>) -> Result<Policy, String> {
    match value {
        None | Some("") => Ok(Policy::Prefer),
        Some("require") => Ok(Policy::Require),
        Some(other) => Err(format!(
            "{POLICY_ENV}={other}: the only value it takes is `require`"
        )),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Settled {
    Use(PathBuf),
    Fallback(String),
    Refuse(String),
}

/// Required passes refuse; the rest say once what was missing and solve with the jar's copy.
pub(crate) fn settle(policy: Policy, built: Result<PathBuf, Unavailable>) -> Settled {
    match (built, policy) {
        (Ok(lib), _) => Settled::Use(lib),
        (Err(why), Policy::Require) => {
            Settled::Refuse(format!("{why}; {POLICY_ENV}=require, so nothing is solved"))
        }
        (Err(why), Policy::Prefer) => Settled::Fallback(format!(
            "warning: {why}; solving with the Alloy jar's own glucose, which on this platform is built without optimisation and runs several times slower (AlloyTools/org.alloytools.alloy#352)"
        )),
    }
}

pub(crate) fn builds_here(os: &str) -> bool {
    matches!(os, "linux" | "macos")
}

pub(crate) fn warn_once(warning: &str) {
    static SAID: OnceLock<()> = OnceLock::new();
    SAID.get_or_init(|| eprintln!("alloy: {warning}"));
}

/// Once per process: every pass in one invocation solves with the same library, and a fallback
/// is said once.
pub(crate) fn prepared(jvm: &Jvm) -> Result<PathBuf, Unavailable> {
    static PREPARED: OnceLock<Result<PathBuf, Unavailable>> = OnceLock::new();
    PREPARED.get_or_init(|| prepare(jvm)).clone()
}

fn prepare(jvm: &Jvm) -> Result<PathBuf, Unavailable> {
    let zig = jvm.zig.clone().map_err(Unavailable::NoCompiler)?;
    let root = internal_tooling::target_dir().join("alloy").join("glucose");
    let src = fetched(&root, jvm)?;
    let lib = built(&root, &src, &zig, jvm)?;
    probe(&root, &lib, jvm)?;
    Ok(lib)
}

fn local_path(source: &Source, path: &str) -> String {
    if source.keep_paths {
        format!("repo/{path}")
    } else {
        path.rsplit('/').next().unwrap_or(path).to_owned()
    }
}

fn pin_digest() -> String {
    let mut h = Sha256::default();
    for source in &SOURCES {
        h.field(source.base.as_bytes());
        for (path, sum) in source.files() {
            h.field(path.as_bytes());
            h.field(sum.as_bytes());
        }
    }
    h.hex()
}

fn verified(dir: &Path) -> Result<(), String> {
    for source in &SOURCES {
        for (path, want) in source.files() {
            let local = dir.join(local_path(source, path));
            let bytes = std::fs::read(&local).map_err(|e| format!("{}: {e}", local.display()))?;
            let got = sha256::hex(&bytes);
            if got != want {
                return Err(format!(
                    "{}{path}: expected sha256 {want}, got {got}",
                    source.base
                ));
            }
        }
    }
    Ok(())
}

fn fetched(root: &Path, jvm: &Jvm) -> Result<PathBuf, Unavailable> {
    let digest = pin_digest();
    let dir = root.join(format!("src-{}", digest.get(..16).unwrap_or(&digest)));
    if verified(&dir).is_ok() {
        return Ok(dir);
    }
    let tmp = root.join(format!(
        "src-{}.{}.tmp",
        digest.get(..16).unwrap_or(&digest),
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp)
        .map_err(|e| Unavailable::Fetch(format!("{}: {e}", tmp.display())))?;
    let fetcher = tmp.join("Fetch.java");
    std::fs::write(&fetcher, FETCHER)
        .map_err(|e| Unavailable::Fetch(format!("{}: {e}", fetcher.display())))?;
    let mut cmd = Command::new(&jvm.java);
    cmd.arg(&fetcher).arg(&tmp);
    for source in &SOURCES {
        for (path, _) in source.files() {
            cmd.arg(format!("{}{path}", source.base))
                .arg(local_path(source, path));
        }
    }
    let out = cmd
        .output()
        .map_err(|e| Unavailable::Fetch(format!("{}: {e}", jvm.java.display())))?;
    let result = if out.status.success() {
        verified(&tmp).map_err(Unavailable::Fetch)
    } else {
        Err(Unavailable::Fetch(tail(&out.stderr)))
    };
    if let Err(e) = result {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(e);
    }
    let _ = std::fs::remove_file(&fetcher);
    if std::fs::rename(&tmp, &dir).is_err() {
        // Another process won the race; its copy is as good, once it verifies.
        let _ = std::fs::remove_dir_all(&tmp);
    }
    verified(&dir).map(|()| dir).map_err(Unavailable::Fetch)
}

/// Everything that decides the library's bytes, so a change to any of them builds afresh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Inputs {
    pub(crate) pins: String,
    pub(crate) flags: String,
    pub(crate) compiler: String,
    pub(crate) jni: String,
    pub(crate) os: String,
    pub(crate) arch: String,
}

pub(crate) fn cache_name(inputs: &Inputs) -> String {
    let mut h = Sha256::default();
    for part in [
        &inputs.pins,
        &inputs.flags,
        &inputs.compiler,
        &inputs.jni,
        &inputs.os,
        &inputs.arch,
    ] {
        h.field(part.as_bytes());
    }
    let hex = h.hex();
    format!(
        "{}-{}-{}",
        inputs.os,
        inputs.arch,
        hex.get(..16).unwrap_or(&hex)
    )
}

pub(crate) fn library_file(os: &str) -> &'static str {
    if os == "macos" {
        "libglucose.dylib"
    } else {
        "libglucose.so"
    }
}

/// The JDK's per-platform JNI header directory, as the JDK lays itself out.
fn jni_platform_dir(os: &str) -> &'static str {
    if os == "macos" { "darwin" } else { "linux" }
}

/// An explicit target: a native one bakes in the builder's CPU features and glibc version, and a
/// cache restored onto an older machine would then hand its JVM instructions or symbols it lacks.
pub(crate) fn target(os: &str, arch: &str) -> String {
    if os == "macos" {
        format!("{arch}-macos")
    } else {
        format!("{arch}-linux-gnu.2.17")
    }
}

/// `zig c++` and everything after it.
pub(crate) fn compile_args(
    os: &str,
    arch: &str,
    src: &Path,
    include: &Path,
    jdk: &Path,
    out: &Path,
) -> Vec<String> {
    let jni = jdk.join("include");
    let mut args = vec!["c++".to_owned(), "-target".to_owned(), target(os, arch)];
    args.extend(FLAGS.iter().map(|f| (*f).to_owned()));
    for dir in [
        src.join("repo"),
        include.to_path_buf(),
        jni.clone(),
        jni.join(jni_platform_dir(os)),
    ] {
        args.push(format!("-I{}", dir.display()));
    }
    args.extend(UNITS.iter().map(|u| src.join(u).display().to_string()));
    args.push("-o".to_owned());
    args.push(out.display().to_string());
    args
}

fn jni_digest(jdk: &Path, os: &str) -> String {
    let include = jdk.join("include");
    let mut h = Sha256::default();
    for file in [
        include.join("jni.h"),
        include.join(jni_platform_dir(os)).join("jni_md.h"),
    ] {
        h.field(&std::fs::read(file).unwrap_or_default());
    }
    h.hex()
}

fn built(root: &Path, src: &Path, zig: &Path, jvm: &Jvm) -> Result<PathBuf, Unavailable> {
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    let jdk = jvm.java_home();
    let version = Command::new(zig)
        .arg("version")
        .output()
        .map_err(|e| Unavailable::NoCompiler(format!("{}: {e}", zig.display())))?;
    let inputs = Inputs {
        pins: pin_digest(),
        flags: format!("{} {} {}", target(os, arch), FLAGS.join(" "), ZLIB_STAND_IN),
        compiler: format!("zig {}", String::from_utf8_lossy(&version.stdout).trim()),
        jni: jni_digest(&jdk, os),
        os: os.to_owned(),
        arch: arch.to_owned(),
    };
    let name = cache_name(&inputs);
    let dir = root.join(&name);
    let lib = dir.join(library_file(os));
    if lib.is_file() {
        return Ok(lib);
    }
    let tmp = root.join(format!("{name}.{}.tmp", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let include = tmp.join("include");
    let classes = tmp.join("classes");
    let fail = |why: String| {
        let _ = std::fs::remove_dir_all(&tmp);
        Unavailable::Build(why)
    };
    std::fs::create_dir_all(&classes).map_err(|e| fail(format!("{}: {e}", classes.display())))?;
    let header = Command::new(&jvm.javac)
        .arg("-nowarn")
        .arg("-h")
        .arg(&include)
        .arg("-d")
        .arg(&classes)
        .arg("-cp")
        .arg(&jvm.jar)
        .arg(src.join("Glucose.java"))
        .output()
        .map_err(|e| fail(format!("{}: {e}", jvm.javac.display())))?;
    if !header.status.success() {
        return Err(fail(format!("javac -h: {}", tail(&header.stderr))));
    }
    std::fs::rename(
        include.join("org_alloytools_solvers_natv_glucose_Glucose.h"),
        include.join("AlloyGlucose.h"),
    )
    .and_then(|()| std::fs::write(include.join("zlib.h"), ZLIB_STAND_IN))
    .map_err(|e| fail(format!("{}: {e}", include.display())))?;
    let started = Instant::now();
    let out = Command::new(zig)
        .args(compile_args(
            os,
            arch,
            src,
            &include,
            &jdk,
            &tmp.join(library_file(os)),
        ))
        .env("ZIG_GLOBAL_CACHE_DIR", root.join("zig-cache"))
        .env("ZIG_LOCAL_CACHE_DIR", root.join("zig-cache"))
        .output()
        .map_err(|e| fail(format!("{}: {e}", zig.display())))?;
    if !out.status.success() {
        return Err(fail(tail(&out.stderr)));
    }
    let _ = std::fs::remove_dir_all(&classes);
    if std::fs::rename(&tmp, &dir).is_err() {
        let _ = std::fs::remove_dir_all(&tmp);
    }
    if !lib.is_file() {
        return Err(Unavailable::Build(format!(
            "{} did not land",
            lib.display()
        )));
    }
    eprintln!(
        "alloy: built glucose from pinned source in {:.1}s, cached as {}",
        started.elapsed().as_secs_f64(),
        lib.display()
    );
    Ok(lib)
}

/// A solve through the adapter exactly as a pass launches it, then the child's own list of
/// mapped libraries: the loader quietly falls back to the jar's copy when its property names a
/// file it cannot use, so success alone proves nothing.
fn probe(root: &Path, lib: &Path, jvm: &Jvm) -> Result<(), Unavailable> {
    let model = root.join("probe.als");
    if std::fs::read_to_string(&model).ok().as_deref() != Some(PROBE) {
        std::fs::write(&model, PROBE)
            .map_err(|e| Unavailable::Load(format!("{}: {e}", model.display())))?;
    }
    let with = Jvm {
        glucose: Some(lib.to_path_buf()),
        ..jvm.clone()
    };
    let mut adapter = Adapter::new(
        &with,
        Machine {
            heap_mb: 512,
            procs: 1,
        },
    )
    .map_err(Unavailable::Load)?;
    adapter
        .parse(&model, &[], "glucose")
        .map_err(|r| Unavailable::Load(r.message))?;
    let ask = Ask {
        index: 0,
        solver: "glucose",
        xml: false,
        text: false,
    };
    let budget = Budget {
        cpu_s: 60,
        wall_s: 120,
    };
    match adapter.solve(&model, &[], &ask, budget) {
        Solved::Found { sat: true, .. } => {}
        other => return Err(Unavailable::Load(format!("a trivial solve gave {other:?}"))),
    }
    let pid = adapter
        .pid()
        .ok_or_else(|| Unavailable::Load("the adapter is gone".to_owned()))?;
    let mapped = mapped_glucose(pid).map_err(Unavailable::Load)?;
    let want = lib.canonicalize().unwrap_or_else(|_| lib.to_path_buf());
    let ours = |p: &PathBuf| p.canonicalize().unwrap_or_else(|_| p.clone()) == want;
    if mapped.iter().any(ours) && mapped.iter().all(ours) {
        Ok(())
    } else {
        Err(Unavailable::Load(format!(
            "it mapped {mapped:?}, not only {}",
            want.display()
        )))
    }
}

/// Every mapped file of a live process whose name says glucose.
fn mapped_glucose(pid: u32) -> Result<Vec<PathBuf>, String> {
    let listing = if cfg!(target_os = "linux") {
        std::fs::read_to_string(format!("/proc/{pid}/maps"))
            .map_err(|e| format!("/proc/{pid}/maps: {e}"))?
            .lines()
            .filter_map(|l| {
                l.find('/')
                    .map(|at| l.get(at..).unwrap_or_default().to_owned())
            })
            .collect::<Vec<_>>()
    } else {
        let out = Command::new("lsof")
            .args(["-p", &pid.to_string(), "-Fn"])
            .output()
            .map_err(|e| format!("lsof: {e}"))?;
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|l| l.strip_prefix('n').map(str::to_owned))
            .collect()
    };
    let mut found: Vec<PathBuf> = listing
        .into_iter()
        .filter(|p| {
            Path::new(p)
                .file_name()
                .is_some_and(|n| n.to_string_lossy().contains("glucose"))
        })
        .map(PathBuf::from)
        .collect();
    found.sort();
    found.dedup();
    Ok(found)
}

fn tail(stderr: &[u8]) -> String {
    let text = String::from_utf8_lossy(stderr);
    let lines: Vec<&str> = text.lines().collect();
    lines
        .get(lines.len().saturating_sub(12)..)
        .unwrap_or_default()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{
        BUILT, Inputs, Policy, SOURCES, Settled, UNITS, Unavailable, builds_here, cache_name,
        compile_args, library_file, local_path, policy_from, settle,
    };

    fn inputs() -> Inputs {
        Inputs {
            pins: "pins".to_owned(),
            flags: "-O3".to_owned(),
            compiler: "zig 0.17.1".to_owned(),
            jni: "jni".to_owned(),
            os: "linux".to_owned(),
            arch: "x86_64".to_owned(),
        }
    }

    #[test]
    fn the_cache_name_moves_with_every_input_and_only_with_them() {
        // A stale library must never be reused across a changed input, and an unchanged machine
        // must never rebuild: the name is the whole of that promise.
        let base = cache_name(&inputs());
        assert_eq!(base, cache_name(&inputs()));
        assert!(base.starts_with("linux-x86_64-"));
        let edits: [fn(&mut Inputs); 6] = [
            |i| i.pins.push('x'),
            |i| i.flags.push('x'),
            |i| i.compiler.push('x'),
            |i| i.jni.push('x'),
            |i| i.os = "macos".to_owned(),
            |i| i.arch = "aarch64".to_owned(),
        ];
        for edit in edits {
            let mut changed = inputs();
            edit(&mut changed);
            assert_ne!(cache_name(&changed), base, "{changed:?}");
        }
    }

    #[test]
    fn the_build_is_release_mode_against_the_platforms_jni_headers() {
        // Optimised and assertions off is the point of the build; the JDK's per-platform header
        // directory and the explicit target are what differ between the platforms that build, and
        // the target, never `native`, keeps the builder's CPU and glibc out of the library.
        let (src, inc, jdk) = (Path::new("/s"), Path::new("/i"), Path::new("/j"));
        let linux = compile_args(
            "linux",
            "x86_64",
            src,
            inc,
            jdk,
            Path::new("/o/libglucose.so"),
        );
        let macos = compile_args(
            "macos",
            "aarch64",
            src,
            inc,
            jdk,
            Path::new("/o/libglucose.dylib"),
        );
        for args in [&linux, &macos] {
            assert_eq!(args.first().map(String::as_str), Some("c++"));
            for flag in ["-O3", "-DNDEBUG", "-shared", "-fPIC"] {
                assert!(
                    args.iter().any(|a| a == flag),
                    "{flag} missing from {args:?}"
                );
            }
            assert!(args.iter().any(|a| a.ends_with("Glucose.cpp")));
            assert!(args.iter().any(|a| a.ends_with("Solver.cc")));
        }
        let platform_dir = |args: &[String], dir: &str| {
            args.iter().any(|a| {
                a.starts_with("-I")
                    && PathBuf::from(&a[2..]).ends_with(Path::new("include").join(dir))
            })
        };
        assert!(platform_dir(&linux, "linux") && !platform_dir(&linux, "darwin"));
        assert!(platform_dir(&macos, "darwin") && !platform_dir(&macos, "linux"));
        assert_eq!(linux.last().map(String::as_str), Some("/o/libglucose.so"));
        assert_eq!(
            linux.get(1..3),
            Some(&["-target".to_owned(), "x86_64-linux-gnu.2.17".to_owned()][..])
        );
        assert_eq!(
            macos.get(1..3),
            Some(&["-target".to_owned(), "aarch64-macos".to_owned()][..])
        );
        assert_eq!(library_file("macos"), "libglucose.dylib");
        assert_eq!(library_file("linux"), "libglucose.so");
    }

    #[test]
    fn only_linux_and_macos_build_since_the_jars_windows_library_is_already_optimised() {
        assert!(builds_here("linux"));
        assert!(builds_here("macos"));
        assert!(!builds_here("windows"));
    }

    #[test]
    fn a_required_pass_refuses_and_any_other_falls_back_saying_why() {
        // Requiring is the task's explicit setting; anything unrecognised is refused rather than
        // read as a looser setting, and every message says what was missing.
        assert_eq!(policy_from(None), Ok(Policy::Prefer));
        assert_eq!(policy_from(Some("")), Ok(Policy::Prefer));
        assert_eq!(policy_from(Some("require")), Ok(Policy::Require));
        assert!(policy_from(Some("yes")).is_err());

        let lib = PathBuf::from("/c/libglucose.so");
        for policy in [Policy::Prefer, Policy::Require] {
            assert_eq!(settle(policy, Ok(lib.clone())), Settled::Use(lib.clone()));
        }
        let missing = || Unavailable::NoCompiler("zig@0.17.1 not installed".to_owned());
        let Settled::Refuse(refusal) = settle(Policy::Require, Err(missing())) else {
            panic!("a required pass must refuse");
        };
        assert!(refusal.contains("mise install"), "{refusal}");
        let Settled::Fallback(warning) = settle(Policy::Prefer, Err(missing())) else {
            panic!("an unrequired pass must fall back");
        };
        assert!(
            warning.contains("mise install") && warning.contains("#352"),
            "{warning}"
        );
        let failed = Unavailable::Build("ld: something".to_owned());
        let Settled::Fallback(warning) = settle(Policy::Prefer, Err(failed)) else {
            panic!("an unrequired pass must fall back");
        };
        assert!(
            warning.contains("building glucose failed: ld: something"),
            "{warning}"
        );
    }

    #[test]
    fn the_recorded_build_names_the_revisions_and_no_machine() {
        // Two machines that built from the same pin must write the same lock row, and the row
        // must name the commits the pin fetches.
        assert!(BUILT.contains("glucose@85b73c4") && BUILT.contains("alloy@59ba203"));
        assert!(!BUILT.contains("zig"));
        let [glucose, glue] = &SOURCES;
        assert!(
            glucose
                .base
                .contains("/85b73c456c53f1daf3cb2571ed4cd18cda7f5756/")
        );
        assert!(
            glue.base
                .contains("/59ba2033993449d483d54acad0e11a7bbf20354f/")
        );
    }

    #[test]
    fn every_pinned_file_has_a_whole_digest_and_lands_where_the_build_reads_it() {
        // A slipped space in the table would drop a file from both the fetch and the check, and
        // the build would then fail far from the cause.
        let files: Vec<(&str, String)> = SOURCES
            .iter()
            .flat_map(|s| s.files().map(move |(path, sum)| (sum, local_path(s, path))))
            .collect();
        assert_eq!(files.len(), 26);
        for (sum, _) in &files {
            assert!(
                sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit()),
                "{sum}"
            );
        }
        for unit in UNITS {
            assert!(
                files.iter().any(|(_, local)| local == unit),
                "{unit} is not fetched"
            );
        }
        assert!(files.iter().any(|(_, local)| local == "Glucose.java"));
    }
}
