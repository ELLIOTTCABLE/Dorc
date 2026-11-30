pub(crate) mod adapter;
pub(crate) mod glucose;
pub(crate) mod runner;

use std::path::{Path, PathBuf};

use crate::json::{Json, Value};
use crate::sha256;

#[derive(Debug, Clone)]
pub(crate) struct Jvm {
    java: PathBuf,
    javac: PathBuf,
    jar: PathBuf,
    /// The pinned C++ compiler, or why it is not here; resolved only where glucose is built.
    zig: Result<PathBuf, String>,
    /// The glucose library the adapter JVM loads instead of the jar's, once one is built.
    glucose: Option<PathBuf>,
}

const JAVA_HOME_ENV: &str = "ALLOY_JAVA_HOME";
const JAR_ENV: &str = "ALLOY_JAR";

impl Jvm {
    pub(crate) fn from_env() -> Result<Self, String> {
        let cache = internal_tooling::target_dir()
            .join("alloy")
            .join("jvm-paths.json");
        let pins = pins();
        let builds = glucose::builds_here(std::env::consts::OS);
        if std::env::var_os(JAVA_HOME_ENV).is_none()
            && let Some(jvm) = std::fs::read_to_string(&cache)
                .ok()
                .and_then(|t| Value::parse(&t))
                .filter(|v| v.str("pins") == pins.as_deref())
                .and_then(|v| {
                    Some(Self {
                        java: PathBuf::from(v.str("java")?),
                        javac: PathBuf::from(v.str("javac")?),
                        jar: PathBuf::from(v.str("jar")?),
                        zig: v.str("zig").map(PathBuf::from).ok_or_else(String::new),
                        glucose: None,
                    })
                })
                .filter(|j| j.java.is_file() && j.javac.is_file() && j.jar.is_file())
                // A record from before `mise install` brought the compiler is re-resolved.
                .filter(|j| !builds || j.zig.as_ref().is_ok_and(|z| z.is_file()))
        {
            return Ok(jvm);
        }
        let jvm = Self::resolve(builds)?;
        if let Some(pins) = pins {
            let mut record = vec![
                ("pins".to_owned(), Json::str(pins)),
                ("java".to_owned(), Json::str(jvm.java.display().to_string())),
                (
                    "javac".to_owned(),
                    Json::str(jvm.javac.display().to_string()),
                ),
                ("jar".to_owned(), Json::str(jvm.jar.display().to_string())),
            ];
            if let Ok(zig) = &jvm.zig {
                record.push(("zig".to_owned(), Json::str(zig.display().to_string())));
            }
            let _ = std::fs::create_dir_all(cache.parent().unwrap_or(&cache));
            let _ = std::fs::write(&cache, Json::Obj(record).render());
        }
        Ok(jvm)
    }

    fn resolve(builds: bool) -> Result<Self, String> {
        let var = |name: &str, tool: &'static str| {
            std::env::var_os(name).map_or_else(
                || std::thread::spawn(move || mise_where(tool)),
                |v| std::thread::spawn(move || Ok(PathBuf::from(v))),
            )
        };
        let (home, dist) = (var(JAVA_HOME_ENV, "java"), var(JAR_ENV, "http:alloy"));
        let zig = builds.then(|| std::thread::spawn(|| mise_where("zig")));
        let joined = |h: std::thread::JoinHandle<Result<PathBuf, String>>| {
            h.join()
                .unwrap_or_else(|_| Err("mise where panicked".to_owned()))
        };
        let home = joined(home)?;
        let dist = joined(dist)?;
        let exe = |name: &str| {
            home.join("bin")
                .join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
        };
        let jar = if dist.is_dir() {
            dist.join("org.alloytools.alloy.dist.jar")
        } else {
            dist
        };
        Ok(Self {
            java: exe("java"),
            javac: exe("javac"),
            jar,
            zig: zig.map_or_else(
                || Err("not used on this platform".to_owned()),
                |h| {
                    joined(h)
                        .map(|dir| dir.join(format!("zig{}", std::env::consts::EXE_SUFFIX)))
                        .map_err(|e| e.lines().next().unwrap_or_default().to_owned())
                },
            ),
            glucose: None,
        })
    }

    fn java_home(&self) -> PathBuf {
        self.java
            .parent()
            .and_then(Path::parent)
            .map_or_else(PathBuf::new, Path::to_path_buf)
    }

    /// Where glucose is built (`glucose.rs`), the JVM this returns loads the built library; a
    /// pass that requires it gets `Err` when it is unavailable, and any other a warning on stderr
    /// and the jar's own copy. Elsewhere it changes nothing.
    pub(crate) fn with_built_glucose(self) -> Result<Self, String> {
        if !glucose::builds_here(std::env::consts::OS) {
            return Ok(self);
        }
        let policy = glucose::policy()?;
        match glucose::settle(policy, glucose::prepared(&self)) {
            glucose::Settled::Use(lib) => Ok(Self {
                glucose: Some(lib),
                ..self
            }),
            glucose::Settled::Fallback(warning) => {
                glucose::warn_once(&warning);
                Ok(self)
            }
            glucose::Settled::Refuse(why) => Err(why),
        }
    }

    /// Which glucose a solve through this JVM uses, for the lock row beside `platform`.
    pub(crate) fn solver_build(&self) -> &'static str {
        if self.glucose.is_some() {
            glucose::BUILT
        } else {
            glucose::BUNDLED
        }
    }
}

fn pins() -> Option<String> {
    let text = std::fs::read_to_string(dorc_testbed::repo_root().join("mise.toml")).ok()?;
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim_start)
        .filter(|l| {
            ["java ", "java=", "\"http:alloy\"", "zig ", "zig="]
                .iter()
                .any(|p| l.starts_with(p))
        })
        .collect();
    (lines.len() == 3).then(|| lines.join("\n"))
}

fn mise_where(tool: &str) -> Result<PathBuf, String> {
    let out = std::process::Command::new("mise")
        .args(["where", tool])
        .current_dir(dorc_testbed::repo_root())
        .output()
        .map_err(|e| format!("mise where {tool}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "mise where {tool}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()))
}

pub(crate) fn adapter_source() -> PathBuf {
    dorc_testbed::repo_root()
        .join("spike")
        .join("verify")
        .join("alloy")
        .join("AlloyAdapter.java")
}

pub(crate) fn adapter_digest() -> Result<String, String> {
    let path = adapter_source();
    std::fs::read(&path)
        .map(|bytes| sha256::hex(&bytes))
        .map_err(|e| format!("{}: {e}", path.display()))
}

pub(crate) fn jar_digest() -> Result<String, String> {
    let path = dorc_testbed::repo_root().join("mise.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    jar_checksum(&text)
        .ok_or_else(|| format!("{}: no pinned checksum for http:alloy", path.display()))
}

fn jar_checksum(mise_toml: &str) -> Option<String> {
    let line = mise_toml
        .lines()
        .find(|l| l.trim_start().starts_with("\"http:alloy\""))?;
    let at = line.find("sha256:")?;
    let hex: String = line
        .get(at.saturating_add(7)..)?
        .chars()
        .take_while(char::is_ascii_hexdigit)
        .collect();
    (hex.len() == 64).then_some(hex)
}

pub(crate) fn expand(path: &Path) -> Vec<PathBuf> {
    if !path.is_dir() {
        return vec![path.to_path_buf()];
    }
    let mut found: Vec<PathBuf> = std::fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "als"))
        .collect();
    found.sort();
    found
}

pub(crate) fn platform() -> &'static str {
    match std::env::consts::OS {
        "windows" => "windows",
        "macos" => "macos",
        _ => "linux",
    }
}

#[cfg(test)]
mod tests {
    use super::jar_checksum;

    #[test]
    fn the_jar_digest_is_the_pin_mise_enforces() {
        let toml = "\"http:alloy\" = { version = \"6.2.0\", url = \"x\", checksum = \"sha256:6b8c1cb5bc93bedfc7c61435c4e1ab6e688a242dc702a394628d9a9801edb78d\" }\n";
        assert_eq!(
            jar_checksum(toml).as_deref(),
            Some("6b8c1cb5bc93bedfc7c61435c4e1ab6e688a242dc702a394628d9a9801edb78d")
        );
        assert_eq!(
            jar_checksum("\"http:alloy\" = { checksum = \"sha256:abc\" }"),
            None
        );
    }
}
