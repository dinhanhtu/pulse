//! Every threshold in one place (FR-008..FR-013). All values are first guesses from the kernel's
//! own PSI scale and common practice, not tuned on real incidents [INFERENCE]; CT-006 lists them
//! as defaults so they can change without changing the contract.

use crate::diag::types::Resource;

/// `(warning, critical)` as `some avg10` percent.
pub const CPU_PSI: (f32, f32) = (20.0, 50.0);
pub const MEM_PSI: (f32, f32) = (10.0, 30.0);
pub const IO_PSI: (f32, f32) = (10.0, 30.0);
/// `full avg10` at which memory pressure is critical on its own.
pub const MEM_FULL_CRIT: f32 = 5.0;
pub const SWAP_PAGES_PER_S: f32 = 100.0;
pub const MAJOR_FAULTS_PER_S: f32 = 200.0;
/// `(warning, critical)` average request wait in ms, judged only above `DISK_MIN_IOPS`.
pub const DISK_AWAIT_MS: (f32, f32) = (50.0, 200.0);
pub const DISK_MIN_IOPS: f32 = 5.0;
/// Queue rule: in flight at this share of `nr_requests`.
pub const QUEUE_SHARE: f32 = 0.8;
/// A throttle event within this many samples counts as "now" (FR-008).
pub const THROTTLE_WINDOW_SAMPLES: usize = 3;
/// Throttled milliseconds per 10 s at which the finding is critical.
pub const THROTTLE_CRIT_MS_PER_10S: f32 = 1000.0;
/// The "held back" finding applies only while the CPU is at least this busy.
pub const BUSY_PCT: f32 = 70.0;
pub const IRQ_SOURCE_PER_S: f32 = 20_000.0;
/// Per-core floor for host-summed per-CPU rows (`LOC`, `RES`, `CAL`, `TLB`), so a healthy
/// 16-core host at ~1.2k `LOC`/core/s (~20k total) does not trip a flat single-source limit.
pub const IRQ_PER_CPU_SOURCE_PER_S: f32 = 5_000.0;
pub const IRQ_TOTAL_PER_S: f32 = 50_000.0;
pub const IRQ_TOTAL_PER_CPU_PER_S: f32 = 15_000.0;
pub const SOFTIRQ_PER_S: f32 = 20_000.0;
/// `TIMER` softirq ticks on every core; keep `SOFTIRQ_PER_S` as the floor on small hosts.
pub const SOFTIRQ_TIMER_PER_CPU_PER_S: f32 = 5_000.0;
pub const GPU_BUSY_PCT: f32 = 95.0;
/// Clock share of the maximum at which an i915 or xe GPU is called "at its top clock".
pub const GPU_CLOCK_SHARE: f32 = 0.95;
/// A finding clears below this share of its entry threshold (FR-020).
pub const CLEAR_SHARE: f32 = 0.7;

pub fn entry(r: Resource) -> f32 {
    match r {
        Resource::Cpu => CPU_PSI.0,
        Resource::Memory => MEM_PSI.0,
        Resource::Io => IO_PSI.0,
    }
}
