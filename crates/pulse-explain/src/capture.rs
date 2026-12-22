//! Reads a child's pipe on its own thread so the child never blocks on a full pipe, keeping only
//! a bounded part of what it wrote (FR-038).

use std::io::Read;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// How long to wait for a pipe's end after the child is gone: a grandchild that inherited the
/// pipe would otherwise hold the reader, and so pulse, forever.
const GRACE: Duration = Duration::from_millis(500);

pub struct Tap {
    buf: Arc<Mutex<Vec<u8>>>,
    done: Receiver<()>,
}

#[derive(Clone, Copy)]
enum Keep {
    First,
    Last,
}

fn tap<R: Read + Send + 'static>(mut r: R, cap: usize, keep: Keep) -> Tap {
    let buf = Arc::new(Mutex::new(Vec::new()));
    let (tx, done) = channel();
    let shared = buf.clone();
    std::thread::spawn(move || {
        let mut chunk = [0u8; 4096];
        while let Ok(n @ 1..) = r.read(&mut chunk) {
            let mut b = shared.lock().unwrap_or_else(PoisonError::into_inner);
            match keep {
                Keep::First => {
                    let room = cap.saturating_sub(b.len());
                    b.extend_from_slice(&chunk[..n.min(room)]);
                }
                Keep::Last => {
                    b.extend_from_slice(&chunk[..n]);
                    let over = b.len().saturating_sub(cap);
                    b.drain(..over);
                }
            }
        }
        let _ = tx.send(());
    });
    Tap { buf, done }
}

/// The first `cap` bytes; the rest is read and dropped.
pub fn head<R: Read + Send + 'static>(r: R, cap: usize) -> Tap {
    tap(r, cap, Keep::First)
}

/// The last `cap` bytes, where a program prints why it failed.
pub fn tail<R: Read + Send + 'static>(r: R, cap: usize) -> Tap {
    tap(r, cap, Keep::Last)
}

impl Tap {
    pub fn collect(self) -> Vec<u8> {
        let _ = self.done.recv_timeout(GRACE);
        std::mem::take(&mut *self.buf.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn head_keeps_the_start_and_tail_keeps_the_end() {
        let data: Vec<u8> = (0..10_000u32).map(|i| (i % 251) as u8).collect();
        assert_eq!(head(Cursor::new(data.clone()), 100).collect(), data[..100]);
        assert_eq!(tail(Cursor::new(data.clone()), 100).collect(), data[9900..]);
    }

    #[test]
    fn short_input_is_kept_whole() {
        assert_eq!(head(Cursor::new(b"abc".to_vec()), 100).collect(), b"abc");
        assert_eq!(tail(Cursor::new(b"abc".to_vec()), 100).collect(), b"abc");
    }
}
