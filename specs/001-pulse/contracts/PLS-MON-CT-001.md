# Contract: PLS-MON-CT-001 — Sampler and Snapshot API (core -> front ends)

**Contract ID**: `PLS-MON-CT-001`
**Type**: Rust crate API (library boundary `pulse-core`)
**Version**: 1.5 (2026-12-22)
**Status**: Frozen (re-frozen at 1.5 by ADR-009, authorised by the user 2026-12-22; re-frozen at 1.4 by ADR-006, there is no 1.3 of this contract: 1.3 is CT-002; re-frozen at 1.2 by ADR-004; 1.1 by ADR-003; 1.0 was frozen by PLS-MON-DOC-001)
**Maps to**: FR(s) `[PLS-MON-FR-001, PLS-MON-FR-002, PLS-MON-FR-003, PLS-MON-FR-004, PLS-MON-FR-005, PLS-MON-FR-006, PLS-MON-FR-007]` · User story `[US1, US3, US7]` · Extended by feature 002 (`PLS-WHY-CT-006`)

## Operation

- **Summary**: A front end subscribes to a set of sections, then receives immutable `Snapshot`s and reads history; the core samples only what is subscribed.
- **Signature**:
  ```text
  Sampler::new(cfg: SamplerConfig) -> Sampler            // cfg: interval (0.5..5 s), history_cap, procfs_root, sysfs_root (roots are injectable for fixture tests)
  Sampler::with_clock(cfg, statvfs, clock: Box<dyn FnMut() -> Instant + Send>) -> Sampler   // the clock stamps every counter read; tests script it (1.2)
  Sampler::set_visible(&mut self, v: VisibleSet)         // VisibleSet { cpu_detail, disks_detail, net_detail, processes, why_slow: bool } (1.5)
  Sampler::sample(&mut self) -> Arc<Snapshot>            // synchronous, one cycle; used by B on its own 1 Hz deadline
  SamplerConfig::process_period(&self) -> Duration       // the shortest time between two process scans: max(interval, 2 s) rounded up to whole cycles (1.4)
  Sampler::spawn(self, wake: impl Fn() + Send + 'static) -> SamplerHandle   // background thread; calls wake() after each new snapshot (A: ctx.request_repaint)
  SamplerHandle::latest(&self) -> Arc<Snapshot>
  SamplerHandle::history(&self) -> Arc<History>          // the history as of the latest snapshot (Sampler::history() likewise)
  SamplerHandle::set_visible(&self, v: VisibleSet)
  History::series(&self, id: &SeriesId) -> &Series<f32>  // read-only view
  ```
- **Auth**: none. Read set: `/proc`, `/sys` (including `/sys/fs/cgroup`), and `/etc/passwd` once at start-up for uid to user-name mapping (`UserNames`; an unreadable file shows the numeric uid). Nothing else is read. While `why_slow` is true (1.5) the read set also holds the diagnostic files listed in `PLS-WHY-CT-006` (pressure files, `vmstat`, `interrupts`, `softirqs`, cpufreq and thermal throttle counters, block queue files, GPU files, driver names); nothing outside `/proc` and `/sys`.

## Request / Response

| Input | Type | Constraints |
|---|---|---|
| `interval` | `Duration` | 0.5 s <= interval <= 5 s, default 1 s |
| `history_cap` | `usize` | 1..=3600, default 300 |
| `VisibleSet` | struct of bools | `processes=false` means no `/proc/<pid>` scan at all (BL-008) |
| `VisibleSet::why_slow` (1.5) | bool, default false | `false` means none of the CT-006 diagnostic files is opened (zero reads, proven by a counter test) |

**Success**: `Snapshot` as in `data-model.md`. `procs` is `Some` only while `processes` is visible, and is `Option<Arc<ProcTable>>` (1.4). `diag` (1.5) is `Some(Arc<Diagnosis>)` only while `why_slow` is true.

**Errors** (never panics, never returns `Err` from `sample()`): a missing or unreadable source yields `None`/absent entries in the snapshot (EC1, EC3); the cycle still completes. Construction fails only with `SamplerError::{BadInterval, BadCap}`.

## Load & Limits

- **Process scan cadence (1.4)**: the process scan (`/proc/<pid>/stat` for every process and the cgroup pass) is the only cost that matters at idle, about 17 ms of CPU per pass, so it runs on its own slower cadence while the panel is open. Let `n = ceil(2 s / interval)` (`n = 1` when `interval >= 2 s`): the scan runs on the first cycle after `processes` becomes true and then on every `n`-th cycle while it stays true; the cycle counter starts over each time `processes` goes false. At the default 1 s interval that is `t = 0, 2, 4 s`, not `1, 3 s`; at 0.5 s `n = 4`; at 1.5 s `n = 2` (3 s, because 1.5 s is below the 2 s floor); with `--interval` of 2 s or more every cycle scans, so the scan follows the interval and 2 s is a floor only when `interval < 2 s`. `SamplerConfig::process_period()` returns `n x interval`. A cycle that does not scan reads no `/proc/<pid>` file and no cgroup file. With `processes = false` nothing changes: no scan at all (BL-008) and `procs` is `None`.
- **Latency budget**: cycle without process scan <= 1 ms CPU (also while the panel is open and the cycle does not scan); with the process scan <= 20 ms CPU for about 400 processes, scaled linearly for more (NFR Performance). CPU time of the sampling thread, not wall time. Measured on this machine: median 13.2 ms at 416 processes (release build, host load average 23); the floor of merely opening and reading every `/proc/<pid>/stat` is 8-16 ms here, which is why 8 ms was not reachable.
- **Rate**: `wake` is called at most once per interval; the front end never polls.
- **Thread safety**: `Snapshot` is `Send + Sync` and immutable; `History` is owned by the sampler and exposed as a cloned read view (`Arc`) per snapshot.
- **Dependency rule**: `pulse-core` depends on no GUI, terminal or graphics crate (CA-1); checked by `cargo tree`.

## Diagnostics cadence (1.5)

- `Snapshot::diag: Option<Arc<Diagnosis>>` is `Some` only while `VisibleSet::why_slow` is true. A diagnostic cycle (read the CT-006 sources, push one `DiagSample` into the rules engine) runs on the first cycle after `why_slow` becomes true and then every `ceil(2 s / interval)`-th cycle, like the process scan; between two diagnostic cycles the snapshot repeats the same `Arc<Diagnosis>` (pointer-equal, never `None`, never a copy). When `why_slow` goes false the engine is reset: the next open starts the warm-up again.
- Any one diagnostic source that costs more than 1 ms is read on the `pulse-slow` thread instead (decided by the cost spike, `specs/002-why-slow/spike-results.md`). The cheap cycle budget (<= 1 ms) holds on cycles that do not run the diagnostic pass.
- The set of drivers is read once per card open, not per cycle.

## Freshness and staleness

- **Rate interval (1.2)**: every rate is `Δcounter / (time of this read − time of the previous read of the same counter)`. The time is taken right after the counter is read: per interface for `/proc/net/dev`, per device for `/proc/diskstats`, per process for `/proc/<pid>/stat`, per unit for cgroup `cpu.stat`. It is never the cycle start, so a slow process scan cannot skew a rate. `Snapshot::dt` is the interval between cycle starts: it detects gaps (DATA-002) and is not a rate divisor. CPU percentages use jiffies and need no time base.
- **Process data between scans (1.4)**: on a cycle that does not scan while `processes` is true, `Snapshot::procs` is `Some` of the same `Arc<ProcTable>` as the previous snapshot (pointer-equal): the last scan's rows, never `None`, never partial, never a copy. A front end tells a new scan from a repeat with `Arc::ptr_eq`; a repeat needs no rebuild, so rows, selection and scroll stay exactly as they are (no flicker). Everything else in the snapshot (`seq`, `at`, `dt`, `cpu`, `mem`, `disks`, `nets`, the slow sensors) is new on every cycle and `History` receives one point per cycle for every series, so the cheap series have no gap and keep the user's interval. The table is therefore at most one scan period (`process_period()`) older than the snapshot that carries it. A process that ended since the scan stays listed until the next scan; an action on it is still decided by the live identity check of CT-003 (`Gone`, `IdentityChanged`).
- **Process rates (1.4)**: per-process and per-unit CPU % are computed at each real scan from the two reads of that process (or cgroup) at the scan times (CT-001 1.2), so each figure now averages over one scan period (2 s at the default) instead of one interval. Process rows have no `fresh` flag. The first scan after the panel opens has no earlier read: every CPU % is 0.0 until the second scan, one scan period later (2 s at the default, 1 s before 1.4). Closing the panel discards the earlier reads, as before.
- Rate samples (disk, network) and `CpuSample` carry `fresh: bool`; they are per cycle and are not affected by the scan cadence. A cycle in which a counter reset or a first read leaves no valid delta sets `fresh = false`; the field keeps the last good value and `History` records a gap (`None`) for that sample instead of a zero (EC2, BL-002).
- Slow sensors (filesystem usage, hwmon temperatures, battery, GPU utilisation) are read on their own `pulse-slow` thread every 4 s, because one embedded-controller read takes 2-14 ms here and would break the cycle budget. A snapshot copies their last values, so these fields can be up to 4 s older than the snapshot (plus the sampling interval). The values change slowly, so the front ends show them without a staleness marker.
- `fs_uuid` is the filesystem UUID when `mountinfo`/sysfs gives one (btrfs multi-device appears once); otherwise it falls back to the source device path, so `FsSample` is still unique per filesystem.
- `SamplerConfig::interval` below 0.5 s fails with `BadInterval`.

## Changelog

| Version | Date | Change | Why / evidence |
|---|---|---|---|
| 1.5 | 2026-12-22 | `VisibleSet::why_slow`; `Snapshot::diag: Option<Arc<Diagnosis>>` (`Some` only while the card is open, held pointer-equal between diagnostic cycles); diagnostic cycle every `ceil(2 s / interval)`-th cycle; the read set grows by the CT-006 files, only while `why_slow` is true; engine reset on fold | ADR-009; feature 002 "why slow", authorised by the user 2026-12-22 (task PLS-WHY-DOC-001); measured cost in `specs/002-why-slow/spike-results.md` and `measurements.md` |
| 1.4 | 2026-12-21 | While the process panel is open the scan runs every `ceil(2 s / interval)`-th cycle (2 s at the default; every cycle when `interval >= 2 s`); `Snapshot::procs` is `Option<Arc<ProcTable>>` and repeats the last scan's `Arc` between scans; `SamplerConfig::process_period()`; process rates stamp at each real scan; no 1.3 (that number is CT-002's) | ADR-006: panel-open idle CPU measured 2.1-2.8 % against the 1.0 % limit; one scan pass costs about 17 ms of CPU (profile in `measurements.md`), so halving the scans is the only change that reaches the limit; the user authorised this one contract change |
| 1.2 | 2026-12-21 | Rates divide by the interval between two reads of the same counter, stamped at the read (was: one stamp per cycle, or per scan, taken before the reads); `Sampler::with_clock`; `Snapshot::dt` documented as the cycle interval, not a rate divisor | ADR-004: `live_unit_cpu_matches_cgroup_counters` missed by 8.42 pp on a ~600 % unit on a loaded host; the cgroup pass over ~125 units takes tens of ms and varies per cycle |
| 1.1 | 2026-12-21 | Scan budget <= 20 ms CPU for about 400 processes (was <= 8 ms for ~500); `fresh: bool` on rate and CPU samples; `SamplerHandle::history()` and `Sampler::history()`; `History::series` takes `&SeriesId`; slow sensors on a 4 s thread with documented staleness; `/etc/passwd` added to the read set; `fs_uuid` fallback to the source device | Phase 2 report items 1, 3, 4, 6, 7, 8: 9-35 ms measured at ~385 processes (floor 8-16 ms), EC reads 2-14 ms, `crates/pulse-core/tests/live_scan.rs` |
| 1.0 | 2026-12-21 | First frozen version | PLS-MON-DOC-001 |
