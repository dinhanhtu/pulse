# Contract: PLS-WHY-CT-006 — Diagnosis API (diag sources, rules engine, hysteresis)

**Contract ID**: `PLS-WHY-CT-006`
**Type**: Rust crate API (library boundary `pulse-core::diag`, read by `pulse-scene::why` and `pulse-explain`)
**Version**: 1.0 (2026-12-22)
**Status**: Frozen (by task PLS-WHY-DOC-001, authorised by the user 2026-12-22; depends on CT-001 1.5 and CT-002 1.4, now applied)
**Maps to**: FR(s) `[PLS-WHY-FR-003, PLS-WHY-FR-004, PLS-WHY-FR-005, PLS-WHY-FR-006, PLS-WHY-FR-007, PLS-WHY-FR-008, PLS-WHY-FR-009, PLS-WHY-FR-010, PLS-WHY-FR-011, PLS-WHY-FR-012, PLS-WHY-FR-013, PLS-WHY-FR-014, PLS-WHY-FR-015, PLS-WHY-FR-016, PLS-WHY-FR-017, PLS-WHY-FR-018, PLS-WHY-FR-019, PLS-WHY-FR-020, PLS-WHY-FR-021, PLS-WHY-FR-022, PLS-WHY-FR-023, PLS-WHY-FR-024]` · User story `[US1, US2, US3, US4, US6, US7]`

## Operation

- **Summary**: Readers turn the diagnostic files into one `DiagSample`; a pure `Diagnoser` turns a stream of samples into a ranked, stable `Diagnosis`. The sampler owns the `Diagnoser` and publishes the latest `Diagnosis` in `Snapshot::diag` while the card is open.
- **Signature**:
  ```text
  diag::read_sample(roots: &Roots, probe: &mut CgroupProbe, now: Instant) -> DiagSample     // never fails; absent source = Avail::Unavailable
  diag::read_drivers(roots: &Roots) -> Avail<Drivers>                                        // once per card open
  Diagnoser::new() -> Diagnoser
  Diagnoser::push(&mut self, s: DiagSample) -> Diagnosis                                     // pure
  Diagnoser::reset(&mut self)                                                                // when the card folds
  Snapshot::diag: Option<Arc<Diagnosis>>                                                      // CT-001 1.5
  ```
  Types: `data-model.md`.
- **Auth**: none, ever. No root, no setuid, no helper process. Read set: the files listed in FR-004 under `/proc` and `/sys`; plus `cgroup.procs` and `/proc/<pid>/{stat,statm,io}` of members of the named cgroup only.

## Request / Response

| Input | Constraint |
|---|---|
| `Roots` | injectable `proc`, `sys`, `cgroup` roots (as `SamplerConfig` today) for fixtures |
| `DiagSample` series | monotonic `at`; the engine never reads a clock |
| cadence | one `read_sample` every `ceil(2 s / interval)` sampler cycles while `VisibleSet::why_slow` |

**Success**: `Diagnosis { ready, findings (<= 8, ranked), calm, unavailable, drivers }`.

**Errors**: none returned. A missing, unreadable or malformed source is `Unavailable(Source)`; a cgroup or pid that vanishes is skipped; a counter that goes backwards skips that rate for one sample. `push` never panics on any input.

## Rules (defaults, FR ids in the table `rules/table.rs`)

| Finding | Enter | Evidence |
|---|---|---|
| CpuPressure | cpu some avg10 >= 20 warn, >= 50 crit | psi, culprit |
| MemoryPressure | mem some >= 10 warn, >= 30 or full >= 5 crit | psi, swap pps, direct reclaim pps, major faults pps, culprit |
| IoPressure | io some >= 10 warn, >= 30 crit | psi, slowest device wait and queue |
| DiskLatency | await >= 50 ms warn, >= 200 ms crit, with >= 5 IO/s; or in-flight >= 0.8 x nr_requests | device class, await, queue |
| ThermalThrottle | throttle count rose within 3 samples; crit at >= 1000 ms per 10 s | count delta, ms |
| CpuHeldBack | only while CPU busy >= 70 %: scaling max < cpuinfo max, no_turbo, boost off, powersave with EPP | cur and max kHz, reason |
| InterruptLoad | one source >= 20 000/s or total >= 50 000/s or NET_RX/TIMER >= 20 000/s | per-second rates, class |
| GpuBusy | amdgpu busy >= 95 % warn; i915/xe clock >= 95 % of max, info | busy, MHz |

These numbers are **defaults** `[INFERENCE]`, not validated on real incidents; they change by editing one table and updating its fixtures, which is a minor version of this contract.

## Hysteresis (units: diagnostic samples)

Raise after 2 consecutive samples over entry; clear after 4 consecutive samples below 0.7 x entry; severity up after 2, down after 4; culprit change after 3 agreeing samples. Ranking: severity desc, fixed rule priority (memory, io, cpu, thermal, disk, interrupts, gpu, held-back), time raised; never current value. The engine holds nothing between a `reset` and the next `push` (a folded card keeps no state).

## Load & Limits

- **Cost** `[INFERENCE: target, to measure in the spike]`: `read_sample` at most 4 ms CPU per call with the descent at its bounds; `push` at most 100 µs. A source measured over 1 ms moves to the slow thread; its data then lags by up to 4 s and the card says so.
- **Bounds**: descent at most 40 pressure-file reads and depth 6; at most 32 pids; at most 8 findings; at most 64 interrupt sources kept (top by rate).
- **Folded**: no call to `read_sample` or `read_drivers` (test with a read counter).
- **Thread safety**: `Diagnosis` is `Send + Sync`, immutable, shared as `Arc`.
- **Dependency rule**: `pulse-core::diag` depends on no GUI, terminal, model or network crate (checked by `cargo tree`).

## Freshness and staleness

- First sample gives `ready = false`. A rate exists only from the second sample; evidence numbers refresh every sample, the finding's sentence, severity and culprit only through the state machine.
- Hidden window: sampling stops with the visible set; on the next open the engine starts again (warm-up repeats).

## Changelog

| Version | Date | Change | Why / evidence |
|---|---|---|---|
| 1.0 | 2026-12-22 | First frozen version; reviewed before freezing, no wording changed | PLS-WHY-DOC-001, ADR-009 |
