use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::detect::{Reply, Source, detect, parse_reply};
use super::*;

pub(super) const KITTY_OK: &[u8] = b"\x1b_Gi=31;OK\x1b\\";
const CELL: &[u8] = b"\x1b[6;16;8t";
pub(super) const DA1_SIXEL: &[u8] = b"\x1b[?62;4;22c";
const DA1_PLAIN: &[u8] = b"\x1b[?1;2c";

/// Replies the terminal gives after a delay, counted from the previous reply.
struct Script(VecDeque<(u64, Vec<u8>)>);

impl Source for Script {
    fn read(&mut self, wait: Duration, buf: &mut [u8]) -> std::io::Result<usize> {
        match self.0.front() {
            Some((ms, _)) if Duration::from_millis(*ms) <= wait => {
                let (ms, bytes) = self.0.pop_front().expect("front");
                std::thread::sleep(Duration::from_millis(ms));
                buf[..bytes.len()].copy_from_slice(&bytes);
                Ok(bytes.len())
            }
            _ => {
                std::thread::sleep(wait);
                Ok(0)
            }
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Sent(pub(super) Rc<RefCell<Vec<u8>>>);

impl std::io::Write for Sent {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub(super) fn io_with(steps: &[(u64, &[u8])]) -> (TermIo, Sent) {
    let sent = Sent::default();
    let script = Script(steps.iter().map(|(d, b)| (*d, b.to_vec())).collect());
    (TermIo::new(sent.clone(), script), sent)
}

fn env() -> Env {
    Env {
        is_tty: true,
        in_tmux: false,
        tmux_passthrough: false,
        cell_px: None,
        pane_origin: (0, 0),
    }
}

pub(super) fn tmux_env(passthrough: bool) -> Env {
    Env {
        in_tmux: true,
        tmux_passthrough: passthrough,
        ..env()
    }
}

#[test]
fn a_kitty_reply_means_kitty_and_the_cell_size_comes_from_the_terminal() {
    let (mut io, sent) = io_with(&[(5, KITTY_OK), (1, CELL), (1, DA1_SIXEL)]);
    let caps = detect(&mut io, None, &env()).unwrap();
    assert_eq!(caps.graphics, Protocol::Kitty);
    assert_eq!(caps.cell_px, (8, 16));
    let q = sent.0.borrow().clone();
    assert!(q.starts_with(b"\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\"));
    assert!(
        q.ends_with(b"\x1b[c"),
        "DA1 goes last: its reply ends the wait"
    );
}

#[test]
fn da1_attribute_4_without_a_kitty_reply_means_sixel() {
    let (mut io, _) = io_with(&[(5, CELL), (1, DA1_SIXEL)]);
    let caps = detect(&mut io, None, &env()).unwrap();
    assert_eq!(caps.graphics, Protocol::Sixel);
}

#[test]
fn da1_without_attribute_4_ends_the_wait_early_with_no_graphics() {
    let (mut io, _) = io_with(&[(5, DA1_PLAIN)]);
    let t = Instant::now();
    let e = detect(&mut io, None, &env()).unwrap_err();
    assert_eq!(e.reason, Reason::Timeout);
    assert!(
        t.elapsed() < Duration::from_millis(300),
        "{:?}",
        t.elapsed()
    );
}

#[test]
fn a_silent_terminal_gives_up_after_500_ms() {
    let (mut io, _) = io_with(&[]);
    let t = Instant::now();
    let e = detect(&mut io, None, &env()).unwrap_err();
    assert_eq!(e.reason, Reason::Timeout);
    let took = t.elapsed();
    assert!(took >= Duration::from_millis(480), "{took:?}");
    assert!(took < Duration::from_millis(900), "{took:?}");
}

#[test]
fn a_forced_protocol_skips_the_wait_when_the_cell_size_is_known() {
    let (mut io, sent) = io_with(&[]);
    let known = Env {
        cell_px: Some((9, 18)),
        ..env()
    };
    let t = Instant::now();
    let caps = detect(&mut io, Some(Protocol::Sixel), &known).unwrap();
    assert_eq!((caps.graphics, caps.cell_px), (Protocol::Sixel, (9, 18)));
    assert!(t.elapsed() < Duration::from_millis(100));
    assert!(sent.0.borrow().is_empty(), "nothing is asked");
}

#[test]
fn no_tty_means_no_graphics_and_nothing_is_written() {
    let (mut io, sent) = io_with(&[(1, KITTY_OK)]);
    let e = detect(
        &mut io,
        None,
        &Env {
            is_tty: false,
            ..env()
        },
    )
    .unwrap_err();
    assert_eq!(e.reason, Reason::NotATty);
    assert!(sent.0.borrow().is_empty());
}

#[test]
fn parse_reply_reads_each_reply_and_ignores_other_bytes() {
    let all = [b"x".as_slice(), KITTY_OK, CELL, DA1_SIXEL].concat();
    assert_eq!(
        parse_reply(&all),
        Reply {
            kitty: true,
            da1: true,
            sixel: true,
            cell_px: Some((8, 16))
        }
    );
    assert_eq!(
        parse_reply(DA1_PLAIN),
        Reply {
            da1: true,
            ..Reply::default()
        }
    );
    assert_eq!(
        parse_reply(b"\x1b_Gi=31;ENOTSUPPORTED:no\x1b\\"),
        Reply::default()
    );
    assert_eq!(
        parse_reply(b"\x1b_Gi=31;OK"),
        Reply::default(),
        "unfinished"
    );
}
