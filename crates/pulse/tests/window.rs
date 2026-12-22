//! TC-016: when the window cannot be opened, `pulse` exits 4 with a message instead of hanging
//! or panicking. No display variable is set, so no compositor is ever contacted.

use std::process::Command;

#[test]
fn no_display_exits_4_with_a_message() {
    let o = Command::new(env!("CARGO_BIN_EXE_pulse"))
        .arg("--no-state")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DISPLAY")
        .output()
        .expect("run pulse");
    assert_eq!(o.status.code(), Some(4), "{o:?}");
    assert!(o.stdout.is_empty());
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.starts_with("pulse: cannot open the window"), "{err:?}");
}
