//! Sources that change slowly and are slow to read, refreshed off the sampling thread.
//!
//! On the reference laptop one `hwmon` temperature read takes 2-6 ms and the battery `status`
//! 9-14 ms (embedded-controller round trips), which alone broke the 1 ms cycle budget. They
//! are read every `PERIOD` on their own thread and the cycle only copies the last values.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::disk::DiskReader;
use super::handle::{lock, park_until};
use super::mounts::Vfs;
use super::{battery, gpu, sensors};
use crate::snapshot::{BatterySample, FsSample, GpuSample, TempSample};

pub const PERIOD: Duration = Duration::from_secs(4);

#[derive(Clone, Default)]
pub(super) struct SlowData {
    pub fs: Vec<FsSample>,
    pub temps: Vec<TempSample>,
    pub battery: Option<BatterySample>,
    pub gpu: Option<GpuSample>,
}

fn read_all(disks: &DiskReader, proc_root: &Path, sys_root: &Path) -> SlowData {
    SlowData {
        fs: disks.read_fs(proc_root, sys_root),
        temps: sensors::read(sys_root),
        battery: battery::read(sys_root),
        gpu: gpu::read(sys_root),
    }
}

pub(super) struct Slow {
    data: Arc<Mutex<SlowData>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Slow {
    /// The first read is synchronous so the priming snapshot is complete.
    pub fn start(proc_root: PathBuf, sys_root: PathBuf, statvfs: fn(&str) -> Option<Vfs>) -> Self {
        let disks = DiskReader::with_statvfs(statvfs);
        let data = Arc::new(Mutex::new(read_all(&disks, &proc_root, &sys_root)));
        let stop = Arc::new(AtomicBool::new(false));
        let (d, s) = (data.clone(), stop.clone());
        let thread = thread::Builder::new()
            .name("pulse-slow".into())
            .spawn(move || {
                let mut next = Instant::now() + PERIOD;
                while !s.load(Ordering::Relaxed) {
                    park_until(&s, next);
                    if s.load(Ordering::Relaxed) {
                        break;
                    }
                    let fresh = read_all(&disks, &proc_root, &sys_root);
                    *lock(&d) = fresh;
                    next = Instant::now() + PERIOD;
                }
            })
            .expect("spawn slow reader");
        Self {
            data,
            stop,
            thread: Some(thread),
        }
    }

    pub fn get(&self) -> SlowData {
        lock(&self.data).clone()
    }
}

impl Drop for Slow {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            t.thread().unpark();
            let _ = t.join();
        }
    }
}
