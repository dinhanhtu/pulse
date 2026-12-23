---
artifact: tasks
feature: 002-why-slow
feat_code: WHY
status: draft
spec_version: 5
created: 2026-12-22
updated: 2026-12-22
pipeline_version: 1.0.10
model: anthropic/claude-sonnet-5-5
---
# Tasks: why slow - kernel-facts card and optional local explainer

**Input**: `specs/002-why-slow/` (spec.md, plan.md, research.md, data-model.md, contracts/PLS-WHY-CT-006..007.md, amendments-proposed.md, testcases.json, behaviors-snapshot.jsonl)

**Prerequisites**: plan.md, spec.md, research.md, data-model.md. The contracts PLS-WHY-CT-006 and CT-007 and the amendments to CT-001, CT-002 and CT-004 were Proposed and are now Frozen / applied (PLS-WHY-DOC-001, authorised by the user 2026-12-22).

**Tests**: Requested by the constitution (`require_tests_on_change`) and the testcases phase: every task under a user story carries a `[TC:...]` or `[BH:...]` tag; write that test first.

**Organization**: Gate and cost spike first (Phase 1), then the core readers (2), the rules engine (3), sampler integration (4), the card in both front ends (5), the idle measurement (6), then the optional explain crate (7-8), optional items (9) and polish (10).

**Project type**: single-stack Rust workspace (estimates use the single-stack table).

## ID Scheme

Task ids are `PLS-WHY-<LAYER>-NNN` (PROJ `PLS`, FEAT `WHY`). Layers as in 001: `BE` = library crates (`pulse-core`, `pulse-scene`, `pulse-explain`) and the `pulse` CLI; `FE` = `pulse-gui`, `pulse-tui`; `INFRA` = workspace, scripts, spikes, gates; `QA` = tests and measurements; `DOC` = documents and decisions. Dependencies use the short form (`BE-018`).

Contract tasks: a `[CT:...]` task builds against one contract. CT-006 and CT-007 are Frozen (PLS-WHY-DOC-001, 2026-12-22).

## Reuse Table

Reuse Table: existing code is extended, not rewritten (decisions and justifications for the NEW rows are in plan.md `## Reuse Table`).

| Element | Decision | Target | Justification (NEW) |
|---|---|---|---|
| `Sampler`, `VisibleSet`, `ScanCadence`, slow thread | EXTEND | `Sampler`@crates/pulse-core/src/sampler/mod.rs | - |
| `UnitPath` and cgroup classification | REUSE | `UnitPath`@crates/pulse-core/src/procs/mod.rs | - |
| `CardId`, `visible_set`, card list, `procrows` pattern | EXTEND | `CardId`@crates/pulse-core/src/fold.rs | - |
| `parity` test, `idle-run.sh`, `privacy-strace.sh`, `check-lines.sh` | EXTEND | `parity`@crates/pulse/tests/parity.rs | - |
| `diag` module (readers, engine, rules) | NEW | - | no existing code reads PSI, vmstat, interrupts, throttle or drm |
| `pulse-scene::why` | NEW | - | one wording for two front ends |
| `pulse-explain` crate | NEW | - | process spawn and config kept out of core and the front ends |

## Spike results that change this list

- INFRA-003 (cost spike): a source over 1 ms moves to the slow thread (BE-019); a total over 4 ms per cycle lengthens the cadence; if the card still cannot fit 1.0 % alone, STOP and ask the user about an ADR-011 exception (DOC-002).
- DOC-001: answered 2026-12-22: BE-030 (hard cap) is in scope as optional; QA-013 uses ollama with `qwen2.5-coder:3b`, optional, never in the default run; explain is behind the non-default Cargo feature `explain` (BE-029, INFRA-005).

---

## Phase 1: Gate, setup and cost spike

**Goal**: Contracts reviewed and frozen, near-limit files split, and the cost of every source measured before the engine is built (R1, R3).

- [x] PLS-WHY-DOC-001 [BH:API-003] [BH:INT-006] Review with the user: PLS-WHY-CT-006, PLS-WHY-CT-007 and `amendments-proposed.md`; on approval set both new contracts `Status: Frozen`, apply the three additive amendments to PLS-MON-CT-001 (1.5), CT-002 (1.4), CT-004 (1.2) with changelog rows, and record answers to the confirm items B-1, B-5, B-6, B-7, C-1, C-5, C-7, C-8 in `clarifications.md`; no `[CT:]` task starts before this (blocks BE-002 and later) (~5m, ~5k tok, human ~0.5h) (note: authorised by user 2026-12-22; contracts reviewed and frozen, amendments applied, ADR-009 and ADR-010 written)
- [x] PLS-WHY-INFRA-001 [P] [TC:TC-044] Split `crates/pulse-scene/src/cards/mod.rs` (185 lines) and `crates/pulse-core/src/theme.rs` (184 lines) behaviour-preservingly so each stays under 200 after the additions; all existing tests pass unchanged (~8m, ~9k tok, human ~1.5h)
- [x] PLS-WHY-INFRA-002 [P] [TC:TC-045] [BH:DATA-005] Fixture skeleton: `crates/pulse-core/tests/fixtures/diag/<case>/{proc,sys,cgroup}` with generic names only (`app-sample.scope`, `svc-a.service`, `blk0`), a `scripts/make-diag-fixtures.sh` that writes them from literal text, and a `PRIVACY` note; extend `scripts/privacy-check.sh` to scan the new fixture tree (~8m, ~9k tok, human ~1.5h)
- [x] PLS-WHY-INFRA-003 [TC:TC-028] [BH:BL-020] SPIKE R1/R3: `crates/pulse-core/examples/diag_cost.rs` plus `scripts/diag-cost.sh` read each diagnostic source 200 times on the reference laptop (system pressure, vmstat, interrupts and softirqs, thermal_throttle sums, cpufreq, `/sys/block/*/stat` and queue, drm, modules, a bounded cgroup descent) and print p50/p95 time and CPU per source and total; write `spike-results.md` with the decision rule: any source over 1 ms goes to the slow thread, total over 4 ms per cycle means a longer cadence; no engine code before this (depends on INFRA-002) (~12m, ~13k tok, human ~2h) — done: spike-results.md; wall time only, not CPU
- [x] PLS-WHY-INFRA-004 [P] [TC:TC-027] [TC:TC-028] Extend `scripts/idle-run.sh` with `--expand why` (seeds a throwaway `ui.toml` under a private `XDG_STATE_HOME` with the card expanded, never the user's file) and a `--folded` regression mode; record the folded baseline of the current build in `measurements.md` before any change to the sampler (depends on INFRA-001) (~10m, ~11k tok, human ~1.5h)

**Phase estimate**: ~5 tasks, ~43m AI time, ~47k tokens, human ~7h

**Checkpoint**: Contracts frozen and amendments applied by the user; cost spike recorded in `spike-results.md`; decision rule applied. If the total cycle cost cannot fit the card-open budget even with the cadence and slow-thread moves, STOP and ask the user about an ADR-011 exception (spec FR-026).

---

## Phase 2: Foundational - pulse-core diag readers

**Goal**: `DiagSample` and a reader for every source, each with an unavailable path, plus the bounded cgroup descent.

**Independent Test**: `cargo test -p pulse-core diag` against fixture roots; every reader has a present, an absent, an unreadable and a malformed case.

- [x] PLS-WHY-BE-001 [CT:PLS-WHY-CT-006] [TC:TC-013] [BH:DATA-005] Test first, then `diag/{mod,types,avail}.rs`: `Avail<T>`, `Source`, `DiagSample`, `Roots` (injectable proc/sys/cgroup roots) and the rule that no source is ever converted to zero (depends on DOC-001) (~10m, ~11k tok, human ~2h)
- [x] PLS-WHY-BE-002 [P] [CT:PLS-WHY-CT-006] [TC:TC-006] [TC:TC-004] [BH:DATA-005] `diag/read/psi.rs`: `/proc/pressure/{cpu,memory,io}` some/full avg10/60/300 and totals, cpu without a full line, absent file, `psi=0`, garbled line (depends on BE-001) (~10m, ~11k tok, human ~2h)
- [x] PLS-WHY-BE-003 [P] [CT:PLS-WHY-CT-006] [TC:TC-007] [TC:TC-023] [BH:DATA-004] `diag/read/vmstat.rs`: `pswpin`, `pswpout`, `pgmajfault`, `allocstall_*`, `pgscan_direct` and the backwards-counter skip (depends on BE-001) (~8m, ~9k tok, human ~1.5h)
- [x] PLS-WHY-BE-004 [P] [CT:PLS-WHY-CT-006] [TC:TC-010] [BH:BL-018] `diag/read/irq.rs`: `/proc/interrupts` totals and the top 64 sources by count, `/proc/softirqs` NET_RX and TIMER, per-CPU column sums, IRQ class from the label shape (depends on BE-001) (~12m, ~13k tok, human ~2h)
- [x] PLS-WHY-BE-005 [P] [CT:PLS-WHY-CT-006] [TC:TC-009] [BH:BL-016] `diag/read/throttle.rs` (sum of `core_throttle_count`, `package_throttle_count`, `thermal_throttle/*_time_ms`) and `diag/read/freq.rs` (cpuinfo max, scaling max/cur, governor, `no_turbo`, boost, EPP; reuse the per-core `scaling_cur_freq` read of `sampler/cpu.rs`) (depends on BE-001) (~12m, ~13k tok, human ~2h)
- [x] PLS-WHY-BE-006 [P] [CT:PLS-WHY-CT-006] [TC:TC-008] [BH:BL-015] `diag/read/blocks.rs`: `/sys/block/*/stat` (ticks, io_ticks, in-flight) and `queue/nr_requests`, device class from the name shape; reuse the existing disk `stat` parser (depends on BE-001) (~10m, ~11k tok, human ~2h)
- [x] PLS-WHY-BE-007 [P] [CT:PLS-WHY-CT-006] [TC:TC-011] [BH:BL-019] `diag/read/gpu.rs`: `/sys/class/drm/card*/device` driver, `gpu_busy_percent` (amdgpu) and frequency files for i915 and xe; unknown or NVIDIA driver gives no rows and no error (depends on BE-001) (~10m, ~11k tok, human ~2h)
- [x] PLS-WHY-BE-008 [P] [CT:PLS-WHY-CT-006] [TC:TC-012] `diag/read/drivers.rs`: `/proc/modules` plus `/sys/module/<m>/version` where present, name, version, use count; read once per card open (depends on BE-001) (~8m, ~9k tok, human ~1.5h)
- [x] PLS-WHY-BE-009 [CT:PLS-WHY-CT-006] [TC:TC-016] [TC:TC-015] [BH:BL-020] `diag/cgroup_probe.rs`: bounded descent (highest `some avg10` child while at least 50 % of its parent and at least the entry threshold, at most 40 reads, depth 6), at most 32 `cgroup.procs` members with CPU tick delta, `VmRSS` and own-process `/proc/<pid>/io`; vanished entries skipped; cgroup v1 returns no unit; reuse `UnitPath` (depends on BE-002, INFRA-002) (~16m, ~18k tok, human ~3h)
- [x] PLS-WHY-BE-010 [CT:PLS-WHY-CT-006] [TC:TC-004] [TC:TC-013] [BH:AUTH-001] `diag::read_sample` assembling all readers and an allow-list test that records every path opened and fails on any other; confirms no privilege is needed (depends on BE-003, BE-004, BE-005, BE-006, BE-007, BE-009) (~12m, ~13k tok, human ~2h)
- [x] PLS-WHY-QA-001 [P] [CT:PLS-WHY-CT-006] [TC:TC-014] [BH:AUTH-001] Contract test for PLS-WHY-CT-006 reads and no-privilege grep (`sudo|pkexec|setuid|chmod u+s` over new code and scripts) in `crates/pulse-core/tests/ct006.rs` (depends on BE-010) (~8m, ~9k tok, human ~1.5h)

**Phase estimate**: ~11 tasks, ~116m AI time, ~128k tokens, human ~21.5h

**Checkpoint**: Every source parses from fixtures and degrades to `Unavailable`; the descent respects its bounds; no I/O outside the allow-list.

---

## Phase 3: User Story 1, 2, 3, 7 - rules engine (Priority: P1/P2)

**Goal**: Pure `Diagnoser::push` with all eight finding types, hysteresis, ranking, warm-up, calm and unavailable handling.

**Independent Test**: `cargo test -p pulse-core diag::engine`: in-memory sample series, one raising and one non-raising per finding type; alternating series for stability.

- [x] PLS-WHY-BE-011 [CT:PLS-WHY-CT-006] [US2] [TC:TC-020] [TC:TC-024] [BH:BL-010] [BH:BL-011] Test first, then `diag/hysteresis.rs`: sample-counted `RuleState` (raise 2, clear 4 under 0.7 x entry, severity up 2 / down 4, culprit change 3) and a 60-sample alternating replay (depends on BE-001) (~12m, ~13k tok, human ~2h)
- [x] PLS-WHY-BE-012 [CT:PLS-WHY-CT-006] [US2] [TC:TC-021] [BH:BL-009] [BH:UI-020] [TC:TC-019] [TC:TC-023] `diag/rank.rs` and `diag/engine.rs`: `Diagnoser::push` and `reset`, ranking by severity then fixed rule priority then time raised, at most 8 findings, warm-up (`ready` after 2 samples), rates only between two samples, backwards counters skipped (depends on BE-011) (~14m, ~15k tok, human ~2.5h)
- [x] PLS-WHY-BE-013 [CT:PLS-WHY-CT-006] [US1] [TC:TC-005] [TC:TC-007] [BH:BL-012] [BH:BL-013] `diag/rules/{table,cpu,memory}.rs`: the one `const` threshold table with the FR id beside every value, CPU pressure, and memory pressure merged with swap, direct reclaim and major faults (depends on BE-012) (~14m, ~15k tok, human ~2.5h)
- [x] PLS-WHY-BE-014 [P] [CT:PLS-WHY-CT-006] [US1] [TC:TC-008] [BH:BL-014] [BH:BL-015] `diag/rules/{io,disk}.rs`: IO pressure with the slowest device, disk latency (await from tick deltas, at least 5 IO/s) and the queue rule (depends on BE-012) (~14m, ~15k tok, human ~2.5h)
- [x] PLS-WHY-BE-015 [P] [CT:PLS-WHY-CT-006] [US7] [TC:TC-009] [BH:BL-016] [BH:BL-017] `diag/rules/{thermal,heldback}.rs`: throttle rise within 3 samples and critical at 1000 ms per 10 s; held-back only while the CPU is at least 70 % busy, with the reason (depends on BE-012) (~14m, ~15k tok, human ~2.5h)
- [x] PLS-WHY-BE-016 [P] [CT:PLS-WHY-CT-006] [US7] [TC:TC-010] [TC:TC-011] [BH:BL-018] [BH:BL-019] `diag/rules/{irq,gpu}.rs`: single source, total, NET_RX and TIMER rates with class; amdgpu busy warning and the i915/xe clock info finding (depends on BE-012) (~14m, ~15k tok, human ~2.5h)
- [x] PLS-WHY-BE-017 [CT:PLS-WHY-CT-006] [US3] [TC:TC-016] [TC:TC-017] [BH:BL-020] Culprit hand-off in the engine: attach `UnitPath` and process name to the finding from the probe, keep them through hysteresis, fall back to the parent when the cgroup vanishes (depends on BE-009, BE-013) (~12m, ~13k tok, human ~2h)
- [x] PLS-WHY-BE-018 [CT:PLS-WHY-CT-006] [US2] [US4] [TC:TC-018] [TC:TC-013] [BH:UI-015] [BH:UI-016] [BH:UI-017] Calm and unavailable results: `Diagnosis::calm` only when ready, no finding and no required source unavailable; `unavailable` list; engine never panics on any input (proptest-free: table-driven with every source missing in turn) (depends on BE-013, BE-014, BE-015, BE-016) (~12m, ~13k tok, human ~2h)
- [x] PLS-WHY-QA-002 [P] [CT:PLS-WHY-CT-006] [US2] [TC:TC-024] [TC:TC-019] [TC:TC-022] [BH:BL-010] Contract test: pure engine (same series, same output, no clock or file import via a compile-time check of the module imports), warm-up, 5 s interval case at the sampler level when available (depends on BE-018) (~10m, ~11k tok, human ~1.5h) — done: the 5 s interval case is tests_diag.rs::at_a_five_second_interval_every_cycle_reads

**Phase estimate**: ~9 tasks, ~116m AI time, ~125k tokens, human ~20h

**Checkpoint**: All finding types and the calm and unavailable results pass fixtures; the engine has no I/O and no clock import.

---

## Phase 4: Sampler integration and Snapshot (Priority: P1)

**Goal**: The sampler owns the engine, samples on a 2 s cadence only while the card is open, and publishes `Snapshot::diag`.

**Independent Test**: `cargo test -p pulse-core --test ct001`: folded read counter, open/fold cycle, pointer-equal `Arc` between cycles, hidden window.

- [x] PLS-WHY-BE-019 [CT:PLS-WHY-CT-006] [US6] [TC:TC-002] [TC:TC-003] [BH:UI-013] Add `VisibleSet::why_slow`, `Snapshot::diag` and `sampler/diag_cycle.rs` (owns the `Diagnoser`, `ScanCadence` of `ceil(2 s / interval)` cycles, `reset` on fold, drivers read once per open); sources measured over 1 ms in INFRA-003 go to the slow thread (depends on BE-018, INFRA-003, INFRA-001) (~16m, ~18k tok, human ~3h) — done: every source read synchronously on the sampler thread; the spike found none over 1 ms at p95, so no slow-thread hand-off or cadence back-off was built
- [x] PLS-WHY-QA-003 [TC:TC-002] [TC:TC-022] [BH:UI-013] Folded-means-no-read counter test (pattern of `process_scans()`), open/fold/re-open warm-up, pointer-equal `Arc` between diag cycles, hidden window stops sampling, interval 5 s gives one sample per cycle (depends on BE-019) (~12m, ~13k tok, human ~2h)
- [x] PLS-WHY-QA-004 [P] [TC:TC-005] Regression: run the full existing `cargo test --workspace` unchanged and confirm no CT-001..005 test was edited except to add `..Default` or the new field (depends on BE-019) (~8m, ~9k tok, human ~1h) — done: no crates/*/tests/ct00N.rs file was touched; existing assertions changed only for the new card (card counts, three goldens, parity now 8 cards) and the TUI detail-test fixture gained a chart because a chartless card now lays out differently

**Phase estimate**: ~3 tasks, ~36m AI time, ~40k tokens, human ~6h

**Checkpoint**: Folded sampler reads nothing new (counter 0); the existing CT-001 tests pass unchanged.

---

## Phase 5: User Story 1, 2, 5 - scene model and the card in both front ends (Priority: P1)

**Goal**: `WhyModel` in `pulse-scene`, `CardId::Why`, severity tokens, and the card in the window and the terminal from the same model.

**Independent Test**: `cargo test -p pulse-scene`, `-p pulse-gui`, `-p pulse-tui`, and `cargo test -p pulse --test parity`.

- [x] PLS-WHY-BE-020 [CT:PLS-WHY-CT-006] [US5] [TC:TC-025] [BH:UI-019] Add `Warn` and `Crit` palette tokens in both themes with a 3:1 contrast test, and `CardId::Why` (serde `why`) with fold persistence round-trip (depends on INFRA-001, DOC-001) (~10m, ~11k tok, human ~1.5h)
- [x] PLS-WHY-BE-021 [US1] [US2] [TC:TC-001] [TC:TC-018] [BH:UI-014] [BH:UI-015] [BH:UI-018] `pulse-scene/src/why/{mod,model,sentences,evidence}.rs`: `why_model(&Diagnosis, interval) -> WhyModel`, headlines (`Checking`, calm, `Nothing found`, ranked), one plain sentence per finding kind, evidence numbers, culprit label, driver lines, interval note; the only place the wording exists (depends on BE-017, BE-018, BE-020) (~16m, ~18k tok, human ~3h)
- [x] PLS-WHY-BE-022 [US1] [TC:TC-001] [TC:TC-002] [BH:UI-013] [BH:UI-020] Card head for `CardId::Why` (folded text `Open to check`), `visible_set` sets `why_slow` for an expanded Why card, at most 3 findings shown and 8 listed in the model (depends on BE-021, BE-019) (~12m, ~13k tok, human ~2h)
- [x] PLS-WHY-FE-001 [US5] [CT:PLS-WHY-CT-006] [TC:TC-025] [TC:TC-026] [BH:UI-018] [BH:UI-019] Window card body in `crates/pulse-gui/src/why.rs` drawing `WhyModel` with egui (severity word plus accent, dim unavailable line, driver list when expanded); no sentence text in this file (depends on BE-022) (~14m, ~15k tok, human ~2.5h) — done as DetailRow tone + note rows in pulse-gui/src/cards/detail.rs, not a separate why.rs
- [x] PLS-WHY-FE-002 [P] [US5] [CT:PLS-WHY-CT-006] [TC:TC-025] [TC:TC-026] [BH:UI-018] [BH:UI-019] Terminal card body in `crates/pulse-tui/src/why.rs` drawing `WhyModel` as styled text; `Tab`/`Enter` and click as for every card (depends on BE-022) (~14m, ~15k tok, human ~2.5h) — done as DetailRow tone + note rows in pulse-tui/src/cards/detail.rs, not a separate why.rs
- [x] PLS-WHY-QA-005 [US5] [TC:TC-025] [BH:UI-018] Extend `crates/pulse/tests/parity.rs` with three fixture diagnoses (findings, calm, unavailable): same headline, rows, severity word, evidence and culprit from both front ends (depends on FE-001, FE-002) (~12m, ~13k tok, human ~2h)
- [ ] PLS-WHY-QA-006 [P] [US5] [TC:TC-026] Headless-cage walk of both front ends with the card expanded by `Tab`+`Enter` and by click, screenshots saved under `docs/output/`, fold state persisted across restart (depends on FE-001, FE-002) (~12m, ~13k tok, human ~2h) — PARTLY (stays open): both front ends now walked under headless cage via `Tab`×7 + `Return` with restart persistence (`ui.toml` kept `expanded = ["why"]`, live screenshots saved locally under `docs/output/qa006-{win,tui}-{0..3}-*.png`, NOT committed because they contain the host NIC name `wlp0s20f3` and driver/process data); window restart caught `Slow: CPU` (35% waiting, `app.slice`) and TUI restart caught `Note: interrupts` (`LOC: 20160/s`). Only pointer click remains unexercised (no `ydotool`/`wlrctl`/`dotool` installed in this environment).

**Phase estimate**: ~7 tasks, ~90m AI time, ~98k tokens, human ~15.5h

**Checkpoint**: Both front ends show the same card from fixtures; parity passes; contrast of the severity tokens at least 3:1.

---

## Phase 6: User Story 6 - idle budget (Priority: P1)

**Goal**: Measure folded idle (regression) and the card-open cost in both front ends; decide on ADR-011 from numbers.

**Independent Test**: `scripts/idle-run.sh` 60 s per front end, folded and with the card open; `diag_cost` example total.

- [x] PLS-WHY-QA-007 [US6] [TC:TC-027] [BH:UI-013] Folded idle regression with the feature built in: 60 s per front end under headless cage, all cards folded, at or below 1.0 %; record in `measurements.md` next to the 001 numbers (depends on QA-003, FE-001, FE-002, INFRA-004) (~10m, ~11k tok, human ~1.5h) — done: folded window 0.466-0.497%, TUI 0.799-0.848%, all under 1.0% (measurements.md)
- [x] PLS-WHY-QA-008 [US6] [TC:TC-028] Card-open cost: 60 s per front end with only the Why card expanded, plus the `diag_cost` total; record numbers, the share of the slow thread, and whether the card alone stays at or below 1.0 % (depends on QA-007) (~12m, ~13k tok, human ~2h) — done: window +0.3 pts, TUI +0.15-0.2 pts over folded; the TUI open totals read 0.983 and 1.033% (run 2 is over 1.0%), busy host, no quiet-host figure; see ADR-011
- [x] PLS-WHY-DOC-002 [US6] [TC:TC-028] Only if QA-008 shows the card alone over 1.0 % after the cost steps: draft ADR-011 (Context / Decision / Measurement conditions / Consequences, as ADR-007) with the numbers and ask the user to approve; otherwise record in `measurements.md` that no exception is needed (depends on QA-008) (~8m, ~9k tok, human ~1h) — done 2026-12-22 on the user's instruction: ADR-011 written as a short record extending ADR-007 (the open Why card is an accepted exception in both front ends; the limit is not loosened)

**Phase estimate**: ~3 tasks, ~30m AI time, ~33k tokens, human ~4.5h

**Checkpoint**: Folded at or below 1.0 % in both front ends and recorded. Card-open numbers recorded. If the card alone exceeds 1.0 %, apply the cost steps (cadence, reuse, slow thread) first; only then draft ADR-011 and ask the user. No exception is pre-approved.

---

## Phase 7: User Story 9 - explain config, scrubber and prompt (Priority: P2)

**Goal**: New crate `pulse-explain`: config, closed `ExplainInput`, class reduction, prompt `explain-v1`, output sanitiser.

**Independent Test**: `cargo test -p pulse-explain`: scrub property test, prompt vocabulary test, config table tests.

- [x] PLS-WHY-INFRA-005 [TC:TC-038] Create `crates/pulse-explain` (deps: `pulse-core`, `serde`, `toml`, `rustix` with `process`; no new external package, `Cargo.lock` diff shows only the new workspace member), workspace lints, and register it in the root `Cargo.toml`; the `pulse` crate depends on it only through the non-default feature `explain` (depends on DOC-001) (~6m, ~7k tok, human ~1h) crate, root workspace dependency and optional `pulse` feature `explain` added; `Cargo.lock` gains only the new member and the edge to it
- [x] PLS-WHY-BE-023 [CT:PLS-WHY-CT-007] [US9] [TC:TC-034] `config.rs`: `ExplainConfig` and validation (kinds, ranges, absolute model path, unknown keys rejected with the key named), `--print-config-example` text, XDG path and `--config` (depends on INFRA-005) (~14m, ~15k tok, human ~2.5h) `config.rs` plus `config/parse.rs`; errors name the dotted key; the model is optional at parse (absent means exit 6 at run time)
- [x] PLS-WHY-BE-024 [CT:PLS-WHY-CT-007] [US9] [TC:TC-032] [TC:TC-033] [BH:INT-006] Test first, then `input.rs`, `class.rs`, `scrub.rs`: closed `ExplainInput` with no `String` field, class reduction from path shape (`UserSession`, `SystemService`, `Application`, `Container`, `Unknown`), device, IRQ and source classes, rounded numbers, CPU count and memory GiB (depends on INFRA-005, BE-018) (~14m, ~15k tok, human ~2.5h) `class.rs` was written together with its test, the other tests were run red first (4 failed) then green
- [x] PLS-WHY-BE-025 [CT:PLS-WHY-CT-007] [US9] [TC:TC-032] [TC:TC-033] [BH:INT-006] `prompt.rs`: template `explain-v1` (at most 2 KiB; findings are facts, no invented causes, at most 6 sentences, at most 3 safe next steps, say so when nothing is wrong), states unavailable data; property test: hostile unit, device, comm and interface strings give a prompt equal to the benign twin and every byte is in the template vocabulary or a digit, point or space (depends on BE-024) (~16m, ~18k tok, human ~3h) template `explain-v1`; findings that do not fit in 2 KiB are cut and counted ("N more findings are not listed")
- [x] PLS-WHY-BE-026 [P] [CT:PLS-WHY-CT-007] [US10] [TC:TC-036] [BH:INT-009] `sanitize.rs`: strip control and ESC characters except newline and tab, cap 4 KiB, whitespace-only is empty, and the fixed label text (depends on INFRA-005) (~8m, ~9k tok, human ~1.5h) also strips the bidi overrides U+202A-202E and U+2066-2069
- [x] PLS-WHY-QA-009 [P] [CT:PLS-WHY-CT-007] [US9] [TC:TC-032] [TC:TC-033] [TC:TC-038] [TC:TC-039] Contract test PLS-WHY-CT-007 for scrub, prompt and config in `crates/pulse-explain/tests/ct007.rs`; `cargo tree` proof that gui and tui do not depend on `pulse-explain` and that `pulse-explain` has no network crate (depends on BE-025, BE-023, BE-026) (~10m, ~11k tok, human ~1.5h) 1200 hostile cases; `cargo tree` proof in `ct007.rs`

**Phase estimate**: ~6 tasks, ~68m AI time, ~75k tokens, human ~12h

**Checkpoint**: The scrubber property test passes with 1000+ hostile cases; the prompt is at most 2 KiB; `cargo tree -p pulse-gui` and `-p pulse-tui` show no `pulse-explain`.

---

## Phase 8: User Story 8, 10 - runner, CLI and failure matrix (Priority: P2)

**Goal**: Spawn without a shell, watchdog, adapters, exit codes, the `pulse explain` subcommand and the fake-runtime matrix.

**Independent Test**: `cargo test -p pulse-explain --test runner_matrix` with `tests/fake-runtime.sh`; `cargo test -p pulse --test explain_cli`.

- [x] PLS-WHY-BE-027 [CT:PLS-WHY-CT-007] [US10] [TC:TC-035] [BH:INT-008] Test first with a fake `Spawner`, then `runner.rs`, `watchdog.rs`, `spawn.rs`: spawn without a shell, same process group, nice 10 via `rustix::process::setpriority`, poll exit every 50 ms and deadline plus `VmRSS` every 200 ms, kill then reap on timeout or breach, stdout cap 64 KiB and stderr cap 8 KiB, model larger than 0.8 x cap refused before spawn (depends on BE-023, BE-026) (~18m, ~20k tok, human ~3.5h) runner, watchdog, spawn, capture, outcome in pulse-explain; 9 runner + 5 watchdog + 3 capture/spawn unit tests; `why_rows` added to pulse-scene so the CLI prints every finding
- [x] PLS-WHY-BE-028 [P] [CT:PLS-WHY-CT-007] [US8] [TC:TC-029] [TC:TC-043] `adapters.rs`: `llama-cli` preset (verified flags: `-m`, `-p`, `-t`, `-c`, `-n`, `-ngl`, `--no-display-prompt`, `--no-conversation`, `--offline`, `--log-disable`; re-check against the installed build), `ollama` preset (`ollama run MODEL --keepalive 0 --nowordwrap`), `custom` argv template (`{model} {threads} {ctx} {max_tokens} {prompt}`, no shell) (depends on BE-023) (~14m, ~15k tok, human ~2.5h) adapters.rs; llama-cli flag set per spec (newer llama.cpp builds need `command = "llama-completion"`, see README); prompt by argv only, stdin null
- [x] PLS-WHY-BE-029 [CT:PLS-WHY-CT-004] [CT:PLS-WHY-CT-007] [US8] [TC:TC-029] [TC:TC-030] [TC:TC-031] [BH:API-003] [BH:INT-007] `crates/pulse/src/{cli,explain,exit}.rs`: `Sub::Explain` (compiled only with the non-default feature `explain`; a default build reports `explain` as a usage error) with `--window`, `--show-prompt`, `--dry-run`, `--yes`, `--config`, `--print-config-example`; tty confirmation `[y/N]` default no; no question off a tty; findings first, label, model text; exit codes 0/1/5/6/7/8/9/64; sample window with the same engine (depends on BE-027, BE-028, BE-025) (~18m, ~20k tok, human ~3.5h) `pulse explain` behind the `explain` feature; default build says how to enable it, exit 64
- [x] PLS-WHY-QA-010 [US10] [TC:TC-035] [TC:TC-036] [BH:API-003] [BH:INT-008] [BH:INT-009] Failure matrix `tests/runner_matrix.rs` with `tests/fake-runtime.sh`: no runtime (5), no model (6), model over cap (6), non-zero (7), killed by signal (7), memory breach (7), timeout (8), empty output (9), hostile output sanitised, child reaped in every case (depends on BE-027) (~16m, ~18k tok, human ~3h) tests/runner_matrix.rs with a static fake-runtime.sh; every child reaped, checked through /proc
- [x] PLS-WHY-QA-011 [P] [US10] [TC:TC-037] [BH:INT-008] Ctrl-C test in the pty rig: SIGINT to the group during a sleeping fake runtime, pulse exits and no child remains; document that SIGTERM to pulse alone or a forking runtime can orphan (depends on BE-029) (~12m, ~13k tok, human ~2h) tests/explain_ctrl_c.rs: SIGINT to the process group; no pty needed
- [x] PLS-WHY-QA-012 [P] [US8] [US9] [TC:TC-030] [TC:TC-031] [TC:TC-034] [TC:TC-029] `crates/pulse/tests/explain_cli.rs`: dry run with no config, `--show-prompt`, pty confirmation N and `--yes`, piped run without question, config error exit 64 naming the key, `--print-config-example` writes no file, default (no `explain`) build and `--features explain` build (depends on BE-029) (~14m, ~15k tok, human ~2.5h) tests/explain_cli.rs (feature explain) and tests/explain_off.rs (default build)

**Phase estimate**: ~6 tasks, ~92m AI time, ~101k tokens, human ~17h

**Checkpoint**: Every failure in the matrix gives its exit code and message and leaves no child; `--dry-run` works with no config; `--no-default-features` still builds.

---

## Phase 9: Optional items (Priority: P3)

**Goal**: Hard memory cap and a real-model smoke run; each only with the user's confirmation.

**Independent Test**: Fake `systemd-run` for the cap; the smoke script against the user's named runtime and model.

- [x] PLS-WHY-BE-030 [CT:PLS-WHY-CT-007] [US11] [TC:TC-041] [TC:TC-042] Optional (the user confirmed 2026-12-22): `hard_cap = "auto"` runs the runtime in `systemd-run --user --scope -p MemoryMax=.. -p MemorySwapMax=0` when usable, falls back to the soft cap with a note otherwise; default `off` touches nothing of systemd (depends on BE-027) (~14m, ~15k tok, human ~2.5h) hardcap.rs: wrap + resolve (probe scope, fall back to the soft cap with one stderr line); tested with a fake Spawner (4 red first) and once for real with systemd-run --user
- [x] PLS-WHY-QA-013 [US8] [TC:TC-043] Marked optional real-model smoke `scripts/explain-smoke.sh` with ollama and `qwen2.5-coder:3b` as the user named it (already installed on the reference host; nothing is downloaded; never part of the default test run): wall time, peak RSS, CPU versus Vulkan when the runtime supports it, recorded in `measurements.md`; no accuracy claim (depends on BE-029) (~10m, ~11k tok, human ~1.5h) one real run recorded in measurements.md: 77.5 s, 2099 MiB peak, 100% CPU; no accuracy claim

**Phase estimate**: ~2 tasks, ~24m AI time, ~26k tokens, human ~4h

**Checkpoint**: Skip a task here if the user answered no (questions 4 and 7 in the report); a skipped task is recorded as such in `tasks.md`, not silently dropped.

---

## Phase 10: Polish and cross-cutting

**Goal**: Privacy proof, documentation, ADRs and every gate.

- [x] PLS-WHY-QA-014 [P] [US9] [TC:TC-039] [BH:INT-006] Extend `scripts/privacy-strace.sh`: 60 s with the card open in both front ends and one fake-runtime explain run; assert no `AF_INET`/`AF_INET6` socket from pulse, only `ui.toml` created, and that `explain.toml` is opened read-only (depends on QA-006, QA-012) (~12m, ~13k tok, human ~2h) Done: `privacy-strace.sh explain` added; window, tui and explain pass; net and write injection fail it; the allow list gained the Part 1 diag reads and `/proc/modules`.
- [x] PLS-WHY-DOC-003 [P] [TC:TC-040] [TC:TC-044] README sections: the card, setting up explain (`--print-config-example`, `llama-cli` and ollama differences), what the prompt contains and that it is shown first, limits (soft cap, orphan, ollama daemon), idle numbers from `measurements.md`; no accuracy claim (depends on QA-007, QA-012) (~12m, ~13k tok, human ~2h) Done: README sections Why slow?, Explain, Privacy, Not verified, Repository; scripts/README; flake package `.#pulse-explain`.
- [x] PLS-WHY-DOC-004 [P] [TC:TC-044] Write `docs/decisions/ADR-009.md` (diagnostic architecture and sampling cost) and `ADR-010.md` (explain integration: shell out, llama-cli recommended, ollama weaker, in-process linking and candle rejected) from the plan text, with the measured numbers (depends on QA-008, QA-012) (~10m, ~11k tok, human ~1.5h) Done: ADR-009 and ADR-010 each gained a "Built" check section.
- [x] PLS-WHY-INFRA-006 [TC:TC-044] [TC:TC-045] Gates: `scripts/check-lines.sh`, `cargo fmt --check`, `cargo clippy --workspace -D warnings`, `cargo test --workspace`, `scripts/privacy-check.sh`, `Cargo.lock` shows no new external package, CT-001..005 changed only as authorised, confirm SC-001..SC-014 in `measurements.md` (depends on DOC-003, DOC-004, QA-014, QA-013) (~12m, ~13k tok, human ~2h) Done: gates run after the last edit; see measurements.md "Success criteria" and the report; the nix build is stated there.
- [ ] PLS-WHY-QA-015 [TC:TC-026] Real-session look by the user: open the card in the window and in the terminal under a real load and a real idle, and judge wording and thresholds; record observations and tune the one threshold table if wanted (depends on INFRA-006) (~10m, ~11k tok, human ~1.5h)

**Phase estimate**: ~5 tasks, ~56m AI time, ~61k tokens, human ~9h

**Checkpoint**: All success criteria SC-001..SC-014 have recorded evidence; open items for the user are listed. QA-016 (a real-session look) belongs to the user.

---

## Dependencies & Execution Order

- **Phase 1**: DOC-001 needs the user and blocks every `[CT:]` task. INFRA-001, INFRA-002 and INFRA-004 can run in parallel with it; INFRA-003 (spike) needs the fixtures.
- **Phase 2** readers BE-002..BE-008 run in parallel after BE-001; BE-009 (descent) and BE-010 (assembly) follow.
- **Phase 3**: BE-011 then BE-012 first; the rule files BE-014, BE-015, BE-016 run in parallel after BE-013 or BE-012; BE-017 (culprit) and BE-018 (calm) close the engine.
- **Phase 4** needs the engine and the spike. **Phase 5**: BE-020 can start right after DOC-001 and INFRA-001; FE-001 and FE-002 run in parallel after BE-022. **Phase 6** needs both front ends.
- **Explain (Phases 7-8)** needs only DOC-001 and the engine (BE-018); it can run in parallel with Phases 4-6 when staffed. Phase 9 is optional; Phase 10 needs everything it checks.

### Parallel example

```text
After BE-001: BE-002, BE-003, BE-004, BE-005, BE-006, BE-007, BE-008 (one file each)
After BE-012: BE-014, BE-015, BE-016
After BE-022: FE-001 and FE-002
```

## Implementation Strategy

1. Phase 1: user review, spike, stop and read `spike-results.md` before the engine is built.
2. Phases 2-3: `cargo test -p pulse-core` green with fixtures only.
3. MVP = Phases 4-5 (the card in both front ends), then Phase 6 measurements.
4. Explain (Phases 7-8) after the user has seen the card; optional items only on confirmation.

## Feature Total

**Tasks**: 57 (26 marked parallel) in 10 phases (Phase 9 holds 2 optional tasks).

**Estimate**: ~671m AI time, ~734k tokens (single-stack), human ~116.5h. First-time integrations (cgroup descent, child-process watchdog) are weighted in the task estimates; `[INFERENCE]` all.

## Notes

- Do not start `[CT:]` tasks before the contracts are frozen (DOC-001).
- Commit after each task or logical group only when the user asks; this planning run committed nothing and implemented nothing.
- Plan-phase warnings carried: card-open idle cost is unmeasured (INFRA-003, QA-008); thresholds are `[INFERENCE]` defaults (QA-015); ollama is a weaker adapter than `llama-cli`.

- Part 2 status (phases 7 to 10): every task is done except PLS-WHY-QA-006 (partly, see ADR-011) and PLS-WHY-QA-015 (the user's real-session look). The nix package was NOT rebuilt after Part 2 on the author's machine (user decision: nix builds overload the host). CI now builds it (`.github/workflows/nix.yml`, packages with `doCheck = false`, tests run from the dev shell); the first CI run is the verification of the `flake.nix` `pulse-explain` package and of `ct007.rs` under CI, and has not run yet.

## Final step

Import to dashboard: `em import-tasks 002-why-slow` (done at the end of the planning run).
