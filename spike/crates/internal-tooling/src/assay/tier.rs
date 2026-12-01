use crate::alloy_jvm::adapter::{Budget, Machine};
use crate::json::{Json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tier {
    Hot,
    Gate,
    Official,
}

pub(super) const CEILING_CPU_S: u64 = 7200;
pub(super) const CEILING_HEAP_MB: u64 = 4096;
pub(super) const DEFER_CLAUSES: u64 = 2_000_000;
/// A conductor's figure, not a measured one: an unattended official pass still ends.
const OFFICIAL_BATCH_S: u64 = 8 * 3600;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Caps {
    pub(super) budget: Budget,
    pub(super) machine: Machine,
    pub(super) batch_s: Option<u64>,
    /// `None`: as many as the machine's available RAM holds, one to four.
    pub(super) children: Option<usize>,
}

impl Caps {
    pub(super) fn json(&self) -> Json {
        let opt = |n: Option<u64>| n.map_or(Json::Null, Json::Num);
        Json::obj([
            ("cpu_s", Json::Num(self.budget.cpu_s)),
            ("wall_s", Json::Num(self.budget.wall_s)),
            ("heap_mb", Json::Num(self.machine.heap_mb)),
            ("procs", Json::Num(u64::from(self.machine.procs))),
            ("batch_s", opt(self.batch_s)),
            (
                "children",
                opt(self.children.and_then(|c| u64::try_from(c).ok())),
            ),
        ])
    }

    pub(super) fn read(v: &Value) -> Option<Self> {
        let nullable = |key: &str| match v.get(key)? {
            Value::Null => Some(None),
            _ => v.u64(key).map(Some),
        };
        Some(Self {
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
}

impl Tier {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Hot => "hot",
            Self::Gate => "gate",
            Self::Official => "official",
        }
    }

    pub(super) fn caps(self) -> Caps {
        let (cpu_s, heap_mb, batch_s, children) = match self {
            Self::Hot => (120, 2048, Some(540), Some(1)),
            Self::Gate => (600, 2048, Some(540), Some(1)),
            Self::Official => (CEILING_CPU_S, CEILING_HEAP_MB, Some(OFFICIAL_BATCH_S), None),
        };
        Caps {
            budget: Budget {
                cpu_s,
                wall_s: cpu_s.saturating_mul(2),
            },
            machine: Machine { heap_mb, procs: 2 },
            batch_s,
            children,
        }
    }

    pub(super) fn trusts_keys(self) -> bool {
        self != Self::Official
    }

    pub(super) fn defers(self) -> bool {
        self == Self::Hot
    }
}

pub(super) fn with_overrides(mut caps: Caps, args: &[String]) -> Result<Caps, String> {
    let mut it = args.iter();
    let (mut wall_given, mut cpu_given) = (false, false);
    while let Some(flag) = it.next() {
        let n = it
            .next()
            .and_then(|v| v.parse::<u64>().ok())
            .ok_or_else(|| format!("{flag} takes a number"))?;
        match flag.as_str() {
            "--cpu" => {
                caps.budget.cpu_s = n;
                cpu_given = true;
            }
            "--timeout" => {
                caps.budget.wall_s = n;
                wall_given = true;
            }
            "--heap" => caps.machine.heap_mb = n,
            "--procs" => {
                caps.machine.procs = u32::try_from(n).map_err(|_| "--procs is too large")?;
            }
            "--batch-timeout" => caps.batch_s = Some(n),
            "--children" if n > 0 => {
                caps.children = Some(usize::try_from(n).map_err(|_| "--children is too large")?);
            }
            "--children" => return Err("--children takes at least 1".to_owned()),
            other => return Err(format!("unknown cap {other}")),
        }
    }
    match (wall_given, cpu_given) {
        (true, false) => caps.budget.cpu_s = caps.budget.wall_s,
        (false, true) => caps.budget.wall_s = caps.budget.cpu_s.saturating_mul(2),
        _ => {}
    }
    Ok(caps)
}

#[cfg(test)]
mod tests {
    use super::{Tier, with_overrides};

    #[test]
    fn caps_override_a_tier_and_wall_follows_cpu_unless_named() {
        let caps = with_overrides(Tier::Hot.caps(), &["--cpu".to_owned(), "300".to_owned()])
            .expect("a number");
        assert_eq!((caps.budget.cpu_s, caps.budget.wall_s), (300, 600));
        let caps = with_overrides(
            Tier::Gate.caps(),
            &[
                "--timeout".to_owned(),
                "30".to_owned(),
                "--batch-timeout".to_owned(),
                "60".to_owned(),
            ],
        )
        .expect("numbers");
        assert_eq!(
            (caps.budget.cpu_s, caps.budget.wall_s, caps.batch_s),
            (30, 30, Some(60)),
            "a wall cap alone caps CPU too, as `mise run alloy` reads it"
        );
        assert!(with_overrides(Tier::Hot.caps(), &["--cpu".to_owned()]).is_err());
        assert!(!Tier::Official.trusts_keys());
    }
}
