//! The terminal's own cursor stays hidden for as long as `pulse tui` runs. FR-033 covers putting
//! it back on the way out; this covers the time in between. A shown cursor, even for the length
//! of one redraw, is what ghostty paints as a hollow box that a later hide does not take away
//! (scripts/term-matrix.md, "Stray cursor box").
#![cfg(feature = "tui")]

#[path = "../../pulse-tui/tests/common/mod.rs"]
mod common;

#[allow(
    dead_code,
    reason = "each test file uses its own part of the shared rig"
)]
mod pty_rig;

use std::time::Duration;

use common::Pty;
use pty_rig::*;

/// Keys that change the layout (focus a card, open and search the panel), then a window resize:
/// each of these makes the program rebuild its screen.
const KEYS: [&[u8]; 8] = [
    b"\t", b"\r", b"\r", b"/", b"600", b"\r", b"\x1b[B", b"\x1b[B",
];

#[test]
fn a_rebuild_never_shows_the_cursor_not_even_for_one_frame() {
    let pty = Pty::open().unwrap();
    let (mut child, mut out) = running(&pty);
    for k in KEYS {
        pty.write(k);
        pty.read_until(&mut out, b"never-appears", Duration::from_millis(400));
    }
    size(&pty, 120, 40, 10, 22);
    signal(&child, "-WINCH");
    assert!(pty.read_until(&mut out, b"_Ga=T,", WAIT));
    pty.read_until(&mut out, b"never-appears", Duration::from_millis(1500));
    let shown = find(&out, SHOWN, 0);
    pty.write(b"q");
    exit_code(&pty, &mut child, &mut out);
    assert_eq!(
        shown,
        None,
        "the cursor was shown while the program ran, after: {:?}",
        shown.map(|i| String::from_utf8_lossy(&out[i.saturating_sub(60)..i]).into_owned())
    );
}
