//! QA-011: Ctrl-C while the runtime works. The terminal sends SIGINT to the whole foreground
//! process group, so the test puts pulse in its own group and signals that group. A runtime that
//! leaves the group, and a SIGTERM to pulse alone, can orphan it: the README says so.
#![cfg(feature = "explain")]

mod explain_rig;

use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use explain_rig::ConfigFile;

fn child_of(pid: u32) -> Option<u32> {
    std::fs::read_to_string(format!("/proc/{pid}/task/{pid}/children"))
        .ok()?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

#[test]
fn ctrl_c_ends_pulse_and_the_runtime_with_it() {
    let cfg = ConfigFile::custom("ctrl-c", "sleep");
    let mut pulse = Command::new(env!("CARGO_BIN_EXE_pulse"))
        .args(["explain", "--yes", "--window", "4", "--config", cfg.arg()])
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let pid = pulse.id();
    let end = Instant::now() + Duration::from_secs(30);
    let runtime = loop {
        if let Some(c) = child_of(pid) {
            break c;
        }
        assert!(Instant::now() < end, "the runtime was never started");
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(Path::new(&format!("/proc/{runtime}")).exists());

    let sent = Command::new("kill")
        .args(["-INT", &format!("-{pid}")])
        .status()
        .unwrap();
    assert!(sent.success());
    let status = pulse.wait().unwrap();
    assert_eq!(status.signal(), Some(2), "pulse died of SIGINT");
    let end = Instant::now() + Duration::from_secs(5);
    while Path::new(&format!("/proc/{runtime}")).exists() {
        assert!(Instant::now() < end, "runtime {runtime} outlived pulse");
        std::thread::sleep(Duration::from_millis(50));
    }
}
