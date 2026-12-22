//! CT-005 detection (TC-024, TC-028) against a scripted terminal on a real pty; the wire
//! format is in ct005_wire.rs.

mod common;

use std::time::{Duration, Instant};

use common::Pty;
use pulse_tui::graphics::detect::{FdSource, TermIo, detect};
use pulse_tui::graphics::{Env, NoGraphics, Protocol, Reason, tmux};
use rustix::termios::{OptionalActions, tcgetattr, tcsetattr};

const KITTY_QUERY: &[u8] = b"\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\";
const KITTY_OK: &[u8] = b"\x1b_Gi=31;OK\x1b\\";

fn env(in_tmux: bool, passthrough: bool, cell_px: Option<(u16, u16)>) -> Env {
    Env {
        is_tty: true,
        in_tmux,
        tmux_passthrough: passthrough,
        cell_px,
        pane_origin: (0, 0),
    }
}

struct Run {
    verdict: Result<pulse_tui::graphics::TerminalCaps, NoGraphics>,
    wrote: Vec<u8>,
    took: Duration,
}

/// The test plays the terminal: it waits for `until` in what the program wrote, then answers.
fn ask(env: Env, forced: Option<Protocol>, until: &[u8], reply: &[u8]) -> Run {
    let pty = Pty::open().unwrap();
    let mut raw = tcgetattr(&pty.slave).unwrap();
    raw.make_raw();
    tcsetattr(&pty.slave, OptionalActions::Now, &raw).unwrap();
    std::thread::scope(|s| {
        let terminal = s.spawn(|| {
            let mut seen = Vec::new();
            if until.is_empty() {
                seen = pty.read_some(Duration::from_millis(300));
            } else {
                pty.read_until(&mut seen, until, Duration::from_secs(3));
                if !reply.is_empty() {
                    pty.write(reply);
                }
            }
            seen
        });
        let mut io = TermIo::new(pty.slave_file(), FdSource(pty.slave_file()));
        let t0 = Instant::now();
        let verdict = detect(&mut io, forced, &env);
        let took = t0.elapsed();
        Run {
            verdict,
            wrote: terminal.join().unwrap(),
            took,
        }
    })
}

fn has(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn a_kitty_terminal_is_found_from_its_reply_and_gives_its_cell_size() {
    let reply = [KITTY_OK, b"\x1b[6;20;10t", b"\x1b[?62;4c"].concat();
    let r = ask(env(false, false, None), None, b"\x1b[c", &reply);
    let caps = r.verdict.unwrap();
    assert_eq!((caps.graphics, caps.cell_px), (Protocol::Kitty, (10, 20)));
    assert!(has(&r.wrote, KITTY_QUERY) && has(&r.wrote, b"\x1b[c"));
}

#[test]
fn da1_with_attribute_4_means_sixel() {
    let r = ask(
        env(false, false, Some((8, 16))),
        None,
        b"\x1b[c",
        b"\x1b[?62;4;22c",
    );
    assert_eq!(r.verdict.unwrap().graphics, Protocol::Sixel);
}

#[test]
fn da1_without_attribute_4_is_no_graphics_at_once_not_after_the_timeout() {
    let r = ask(
        env(false, false, Some((8, 16))),
        None,
        b"\x1b[c",
        b"\x1b[?1;2c",
    );
    assert_eq!(r.verdict.unwrap_err().reason, Reason::Timeout);
    assert!(r.took < Duration::from_millis(400), "{:?}", r.took);
}

#[test]
fn a_silent_terminal_is_given_500_ms_and_then_refused() {
    let r = ask(env(false, false, Some((8, 16))), None, b"\x1b[c", b"");
    assert_eq!(r.verdict.unwrap_err().reason, Reason::Timeout);
    assert!(r.took >= Duration::from_millis(490), "{:?}", r.took);
    assert!(r.took < Duration::from_secs(3), "{:?}", r.took);
}

#[test]
fn a_forced_protocol_asks_nothing_when_the_cell_size_is_known() {
    let r = ask(
        env(false, false, Some((9, 18))),
        Some(Protocol::Sixel),
        b"",
        b"",
    );
    let caps = r.verdict.unwrap();
    assert_eq!((caps.graphics, caps.cell_px), (Protocol::Sixel, (9, 18)));
    assert!(r.wrote.is_empty(), "{:?}", r.wrote);
}

#[test]
fn inside_tmux_the_query_travels_in_a_dcs_and_passthrough_off_is_refused_unasked() {
    let on = ask(env(true, true, Some((8, 16))), None, b"\x1b[c", KITTY_OK);
    assert_eq!(on.verdict.unwrap().graphics, Protocol::Kitty);
    assert!(has(&on.wrote, &tmux::wrap(KITTY_QUERY)));
    let off = ask(env(true, false, Some((8, 16))), None, b"", b"");
    assert_eq!(off.verdict.unwrap_err().reason, Reason::TmuxNoPassthrough);
    assert!(off.wrote.is_empty());
}
