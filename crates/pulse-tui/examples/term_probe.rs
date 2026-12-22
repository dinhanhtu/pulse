//! Child process for tests/term.rs: takes the terminal, then leaves by the way named in argv.

use std::time::Duration;

use pulse_tui::graphics::Protocol;
use pulse_tui::term::Guard;

fn main() {
    let how = std::env::args().nth(1).unwrap_or_default();
    let guard = Guard::enter().expect("raw mode");
    guard.screen(Protocol::Kitty, false).expect("screen");
    match how.as_str() {
        "panic" => panic!("probe panic"),
        "wait" => std::thread::sleep(Duration::from_secs(30)),
        _ => {}
    }
}
