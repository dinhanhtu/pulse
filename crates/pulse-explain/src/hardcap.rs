//! Optional kernel-enforced memory limit (FR-037, off by default): the runtime is started inside
//! a transient user scope with `MemoryMax` and no swap. It only adds to the soft cap; where
//! systemd cannot do it the soft cap stays the only limit, and the user is told once.

use std::path::PathBuf;
use std::time::Duration;

use crate::config::{ExplainConfig, HardCap};
use crate::spawn::{ExitKind, RuntimeSpec, Spawner};
use crate::watchdog::{Timing, Verdict, watch};

const PROGRAM: &str = "systemd-run";
/// A trial scope that has not ended by now is not working.
const PROBE_LIMIT: Duration = Duration::from_secs(5);

fn scope_args(memory_mib: u64) -> Vec<String> {
    ["--user", "--scope", "--quiet", "-p"]
        .map(str::to_owned)
        .into_iter()
        .chain([format!("MemoryMax={memory_mib}M")])
        .chain(["-p", "MemorySwapMax=0"].map(str::to_owned))
        .collect()
}

/// `systemd-run` execs the program inside the scope, so the pid the watchdog measures is the
/// runtime's own.
pub fn wrap(spec: RuntimeSpec, memory_mib: u64) -> RuntimeSpec {
    let mut argv = scope_args(memory_mib);
    argv.push("--".to_owned());
    argv.push(spec.program.to_string_lossy().into_owned());
    argv.extend(spec.argv);
    RuntimeSpec {
        program: PathBuf::from(PROGRAM),
        argv,
    }
}

/// Turns `auto` into `off` when a trial scope does not start. The return value is the one line
/// to show the user.
pub fn resolve(cfg: &mut ExplainConfig, spawner: &mut dyn Spawner) -> Option<String> {
    let timing = Timing {
        deadline: PROBE_LIMIT,
        poll: Duration::from_millis(20),
        rss_every: PROBE_LIMIT,
    };
    resolve_within(cfg, spawner, &timing)
}

fn resolve_within(
    cfg: &mut ExplainConfig,
    spawner: &mut dyn Spawner,
    timing: &Timing,
) -> Option<String> {
    if cfg.hard_cap != HardCap::Auto {
        return None;
    }
    let trial = wrap(
        RuntimeSpec {
            program: PathBuf::from("true"),
            argv: Vec::new(),
        },
        cfg.memory_mib,
    );
    let usable = spawner.spawn(&trial).is_ok_and(|mut child| {
        let v = watch(child.as_mut(), timing, u64::MAX);
        let _ = child.finish();
        matches!(v, Ok(Verdict::Exited(ExitKind::Code(0))))
    });
    if usable {
        return None;
    }
    cfg.hard_cap = HardCap::Off;
    Some(
        "pulse: hard_cap = \"auto\" is not usable here (systemd-run --user --scope failed); using the soft memory limit only"
            .to_owned(),
    )
}

#[cfg(test)]
mod tests;
