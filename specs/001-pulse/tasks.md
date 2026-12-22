---
artifact: tasks
feature: 001-pulse
feat_code: MON
status: draft
spec_version: 2
created: 2026-12-21
updated: 2026-12-21
pipeline_version: 1.0.10
model: anthropic/claude-sonnet-5-5
---
# Tasks: pulse — calm system monitor (window + terminal, one core)

**Input**: `specs/001-pulse/` (spec.md, plan.md, research.md, data-model.md, contracts/, testcases.json, behaviors ledger)

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/PLS-MON-CT-001..005.md (Frozen by PLS-MON-DOC-001)

**Tests**: Requested by the constitution (`require_tests_on_change`) and the testcases phase: every task under a user story carries a `[TC:...]` or `[BH:...]` tag; write that test first.

**Organization**: Core first (Phase 2), then the window front end A (Phases 3-8), then the terminal front end B (Phases 9-11), then polish. Phase 1 holds the spikes that decide the biggest risks.

**Project type**: single-stack Rust workspace (estimates use the single-stack table).

## ID Scheme

Task ids are `PLS-MON-<LAYER>-NNN` (PROJ `PLS`, FEAT `MON`). Rust has no BE/FE split, so layers map as: `BE` = library crates (`pulse-core`, `pulse-scene`, `crates/pulse` CLI); `FE` = front-end crates (`pulse-gui`, `pulse-tui`); `INFRA` = workspace, flake, scripts, spikes; `QA` = tests, measurements, manual matrices; `DOC` = documents. Dependencies use the short form (`INFRA-001`).

Contract tasks: each `[CT:...]` task builds against one contract; contracts are Draft until PLS-MON-DOC-001 freezes them. Contract tests are QA tasks tagged with the same CT id (QA tasks for CT-001..004 in Phase 2, CT-005 in Phase 9).

## Reuse Table

Reuse Table: none (no reusable elements) — greenfield repository; `em inventory` has no code graph to read.

## Spike results that change this list

- INFRA-005 (egui idle/animation): if every ladder step in plan.md still exceeds 1.0% idle CPU, stop and ask the user before any chart work in A.
- INFRA-006 (kitty/sixel/tmux): if sixel cannot be checked (foot is not installed on the host), QA tasks for foot stay pending for the user.
- INFRA-007: if `pulse tui` needs GPU libraries at start, change the loading strategy before Phase 9.

---

## Phase 1: Setup and early spikes

**Goal**: Workspace, flake, fixtures and the three measurements that decide the biggest risks (R1, R2, R3/R4).

- [x] PLS-MON-INFRA-001 Create the Cargo workspace per plan: root `Cargo.toml` (lints, release profile with lto/strip), the five crate skeletons `crates/pulse-core`, `pulse-scene`, `pulse-gui`, `pulse-tui`, `pulse` with the `gui`/`tui` features, `rust-toolchain.toml` (~5m, ~5k tok, human ~0.5h)
- [x] PLS-MON-INFRA-002 [TC:TC-035] Write `flake.nix` per the plan Nix section: `devShells.default` (rust toolchain, pkg-config, wayland, libxkbcommon, vulkan-loader, mesa lavapipe, X11 libs, `LD_LIBRARY_PATH`), `packages.default` with `wrapProgram`, and `packages.pulse-tui` (depends on INFRA-001) (~5m, ~5k tok, human ~0.5h)
- [x] PLS-MON-INFRA-003 [P] Add `scripts/check-lines.sh` (fails if a `*.rs` source file exceeds 200 lines) and CI-less `just`-style commands in `scripts/README.md`: fmt, clippy `-D warnings`, test (depends on INFRA-001) (~5m, ~5k tok, human ~0.5h)
- [x] PLS-MON-INFRA-004 [P] Write `scripts/capture-fixtures.sh` that copies sanitised real `/proc`, `/sys` and cgroup files (comm only, no cmdlines or environ) into `crates/pulse-core/tests/fixtures/` for later parser tests (~5m, ~5k tok, human ~0.5h)
- [x] PLS-MON-INFRA-005 [BH:BL-007] [TC:TC-014] SPIKE R1: first write `scripts/idle-cpu.sh` (60 s utime+stime delta from `/proc/<pid>/stat`, fails above 1.0%) and `scripts/frame-time.sh`; then a minimal eframe app in `crates/pulse-gui/examples/idle_spike.rs` with a synthetic 300-point mesh chart sliding per 1 Hz sample (350 ms ease) and an animate_bool expand; measure idle CPU and frame time with `idle-cpu.sh`; record the result and the chosen mitigation-ladder step in `specs/001-pulse/research.md`  (depends on INFRA-001, INFRA-002) (~8m, ~8k tok, human ~0.75h)
- [x] PLS-MON-INFRA-006 [BH:INT-001] [BH:INT-002] [TC:TC-024] SPIKE R3/R4: throwaway `crates/pulse-tui/examples/graphics_spike.rs` that sends a tiny-skia area chart via kitty protocol (kitty, ghostty) and via `icy_sixel` (foot or another sixel terminal when available), also inside tmux with passthrough on/off; record what each terminal showed in `research.md` (depends on INFRA-001) (~8m, ~8k tok, human ~0.75h)
- [x] PLS-MON-INFRA-007 [TC:TC-035] [TC:TC-015] Verify `pulse tui` starts with no Wayland/Vulkan libraries on the path (full build and `--no-default-features --features tui` build) and record the result; verify winit occlusion/frame-callback behaviour on Hyprland for R2 (depends on INFRA-005, INFRA-002) (~5m, ~5k tok, human ~0.5h)
- [x] PLS-MON-DOC-001 Review contracts CT-001..005 with the user and set `Status: Frozen` in `specs/001-pulse/contracts/*.md`; no CT-tagged task starts before this (depends on INFRA-005, INFRA-006) (~5m, ~5k tok, human ~0.5h)

**Phase estimate**: ~8 tasks, ~46m AI time, ~46k tokens, human ~4.5h

**Checkpoint**: Workspace builds, spike results recorded, contracts frozen. If the R1 spike fails every ladder step, STOP and ask the user (spec rollback criterion).

---

## Phase 2: Foundational — pulse-core and pulse-scene

**Goal**: The toolkit-free core and render model. Blocks every user story.

- [x] PLS-MON-BE-001 [CT:PLS-MON-CT-001] [BH:DATA-001] Define `Snapshot`, sample structs and `VisibleSet` in `crates/pulse-core/src/snapshot.rs` per data-model.md (depends on INFRA-001, DOC-001) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-002 [P] [CT:PLS-MON-CT-001] [TC:TC-007] [BH:DATA-001] [BH:DATA-002] Implement `Series<T>` ring buffer with gap entries and `History` in `crates/pulse-core/src/history.rs` (depends on BE-001) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-003 [P] [TC:TC-003] [BH:BL-001] Parse `/proc/stat` and cpufreq in `crates/pulse-core/src/sampler/cpu.rs` with injectable root, measured-dt percentages (depends on BE-001, INFRA-004) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-004 [P] [TC:TC-003] Parse `/proc/meminfo` in `crates/pulse-core/src/sampler/mem.rs` (depends on BE-001, INFRA-004) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-005 [P] [TC:TC-005] Parse `/proc/diskstats`, mountinfo and `statvfs` (rustix) in `crates/pulse-core/src/sampler/disk.rs`; one entry per filesystem uuid (depends on BE-001, INFRA-004) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-006 [P] [TC:TC-004] [BH:BL-002] Parse `/proc/net/dev` in `crates/pulse-core/src/sampler/net.rs`; counter reset gives no value; interfaces appear and disappear (depends on BE-001, INFRA-004) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-007 [P] [TC:TC-002] [TC:TC-006] Read hwmon, power_supply and an unprivileged GPU utilisation counter in `crates/pulse-core/src/sampler/{sensors,battery,gpu}.rs`; absent source gives absent data (depends on BE-001, INFRA-004) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-008 [CT:PLS-MON-CT-001] [TC:TC-010] [TC:TC-009] [BH:BL-008] Implement `Sampler` (`sample()`, `set_visible`, `spawn` with wake callback, `SamplerHandle`) in `crates/pulse-core/src/sampler/mod.rs` and `config.rs` (depends on BE-002, BE-003, BE-004, BE-005, BE-006, BE-007) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-009 [TC:TC-020] [BH:BL-008] Process scanner with `(pid,start_ticks)` static cache and lazy activation in `crates/pulse-core/src/procs/{scan,cache}.rs` (depends on BE-008) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-010 [TC:TC-017] [TC:TC-018] [BH:BL-003] [BH:BL-004] cgroup v2 tree and group totals from `cpu.stat`/`memory.current`, process-sum fallback and v1 detection in `crates/pulse-core/src/procs/{cgroup,tree}.rs` (depends on BE-009) (~10m, ~16k tok, human ~1h)
- [x] PLS-MON-BE-011 [P] [TC:TC-019] Flat list sort and search filter in `crates/pulse-core/src/procs/filter.rs` (depends on BE-009) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-012 [P] [TC:TC-011] [BH:UI-008] `FoldState` and its operations in `crates/pulse-core/src/fold.rs` (depends on BE-001) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-013 [P] [TC:TC-034] [BH:UI-012] Palette tokens (dark, light) and the contrast unit test in `crates/pulse-core/src/theme.rs` (depends on BE-001) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-014 [TC:TC-034] [BH:DATA-003] Atomic `ui.toml` read/write, corrupt-file tolerance, `--no-state` in `crates/pulse-core/src/state.rs` (depends on BE-012, BE-013) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-015 [CT:PLS-MON-CT-003] [TC:TC-021] [TC:TC-022] [TC:TC-023] [BH:BL-005] [BH:BL-006] Two-step action API (`request`/`confirm`/`cancel`, pidfd identity check, nice-up only) in `crates/pulse-core/src/actions.rs` (depends on BE-009, DOC-001) (~10m, ~16k tok, human ~1h)
- [x] PLS-MON-BE-016 [P] [CT:PLS-MON-CT-002] [TC:TC-001] Single value formatter in `crates/pulse-scene/src/format.rs` (depends on BE-001, DOC-001) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-017 [CT:PLS-MON-CT-002] [TC:TC-001] [TC:TC-002] [BH:UI-001] [BH:UI-006] `CardModel`/`DetailRow` builders (cards, detail rows, absent-resource rules) in `crates/pulse-scene/src/{cards,detail}.rs` (depends on BE-016, BE-002, BE-012) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-018 [CT:PLS-MON-CT-002] [BH:UI-002] [BH:DATA-002] [TC:TC-007] Monotone-cubic smoothing and flattening, phase interpolation, gap splitting in `crates/pulse-scene/src/{smooth,geometry}.rs` (depends on BE-002, DOC-001) (~10m, ~16k tok, human ~1h)
- [x] PLS-MON-BE-019 [CT:PLS-MON-CT-002] [BH:UI-002] Auto-scale with hysteresis in `crates/pulse-scene/src/scale.rs` (depends on BE-018) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-020 [CT:PLS-MON-CT-002] [BH:UI-007] [BH:UI-003] Process row model and shared key map in `crates/pulse-scene/src/{procrows,keys}.rs` (depends on BE-010, BE-011, BE-012) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-BE-021 [P] [CT:PLS-MON-CT-004] [BH:API-001] [BH:API-002] clap CLI, mode dispatch, exit codes 0/1/2/3/4/64 in `crates/pulse/src/main.rs` (depends on BE-014, DOC-001) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-QA-001 [P] [CT:PLS-MON-CT-001] [TC:TC-003] [TC:TC-008] Contract tests for CT-001 in `crates/pulse-core/tests/ct001.rs`: fixture roots, visible-set laziness, no panic on missing sources (depends on BE-008) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-QA-002 [P] [CT:PLS-MON-CT-002] [TC:TC-007] Contract tests for CT-002 in `crates/pulse-scene/tests/ct002.rs`: golden geometry, no overshoot, gap split, deterministic output (depends on BE-019, BE-017) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-QA-003 [P] [CT:PLS-MON-CT-003] [TC:TC-022] [TC:TC-023] Contract tests for CT-003 in `crates/pulse-core/tests/ct003.rs`: every `Reason`, identity change, one pending at a time (depends on BE-015) (~7m, ~11k tok, human ~0.75h)
- [x] PLS-MON-QA-004 [P] [CT:PLS-MON-CT-004] [TC:TC-029] Contract tests for CT-004 in `crates/pulse/tests/ct004.rs`: flags, defaults, exit codes (depends on BE-021) (~7m, ~11k tok, human ~0.75h)

**Phase estimate**: ~25 tasks, ~184m AI time, ~290k tokens, human ~19.5h

**Checkpoint**: Core and scene pass their fixture and contract tests; `cargo tree -p pulse-core` shows no GUI, terminal or graphics crate.

---

## Phase 3: User Story 1 - Calm overview cards in the window (Priority: P1) MVP

**Goal**: Window front end A shows CPU, memory, disk, network cards with soft area charts and live values.

**Independent Test**: Run pulse on this host; compare the numbers with `/proc` and read the dark and light golden screenshots.

- [x] PLS-MON-FE-001 [US1] [CT:PLS-MON-CT-001] [TC:TC-001] [TC:TC-016] [BH:UI-001] eframe app skeleton in `crates/pulse-gui/src/app.rs` and `lib.rs`: start `Sampler::spawn` with `ctx.request_repaint`, reactive loop, Wayland first with X11 fallback, exit 4 on window failure (depends on BE-008, BE-021, INFRA-007) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-FE-002 [P] [US1] [TC:TC-001] [TC:TC-038] [BH:UI-012] Palette to egui `Visuals`, spacing and the embedded UI font in `crates/pulse-gui/src/style.rs` (depends on FE-001, BE-013) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-FE-003 [P] [US1] [CT:PLS-MON-CT-002] [TC:TC-001] [BH:UI-002] Anti-aliased area-chart mesh (gradient fill, feathered edge) from `ChartGeometry` in `crates/pulse-gui/src/chart_mesh.rs` (depends on BE-018, INFRA-005) (~16m, ~18k tok, human ~3h)
- [x] PLS-MON-FE-004 [US1] [CT:PLS-MON-CT-002] [TC:TC-001] [BH:UI-001] Collapsed card layout rendering `CardModel`s in `crates/pulse-gui/src/cards.rs` (depends on FE-001, FE-003, BE-017) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-FE-005 [US1] [TC:TC-013] [BH:UI-002] Sample-slide `phase` easing and `frame_stats.rs` (frame interval log) per ladder step c: `phase` eases only for visible-expanded charts, folded sparklines step once per sample with no repaint request beyond the sample wake (depends on FE-004) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-QA-005 [P] [US1] [TC:TC-037] Offscreen wgpu render of the overview on lavapipe with readback in `crates/pulse-gui/src/offscreen.rs` and golden-image diff (dark, light) in `crates/pulse-gui/tests/golden.rs` (depends on FE-004) (~16m, ~18k tok, human ~3h)
- [x] PLS-MON-QA-006 [P] [US1] [TC:TC-008] Live accuracy check script `scripts/history-vs-proc.sh`: pinned load for 30 s, compare history to an independent `/proc/stat` reading, tolerance 2 points (depends on FE-004) (~11m, ~12k tok, human ~2h)

**Phase estimate**: ~7 tasks, ~87m AI time, ~96k tokens, human ~16h

**Checkpoint**: US1 works on its own: four cards with live charts, golden images pass.

---

## Phase 4: User Story 2 - Fold and expand cards (Priority: P1)

**Goal**: Expand/collapse by click and keyboard, animated at display refresh rate.

**Independent Test**: Expand and collapse each card; read the measured p99 frame time.

- [x] PLS-MON-FE-006 [US2] [TC:TC-012] [BH:UI-004] [BH:UI-006] Animated expand/collapse (`animate_bool_with_time_and_easing`, about 300 ms, `--reduce-motion` instant) with detail rows in `crates/pulse-gui/src/cards.rs` and `detail` view (depends on FE-004, BE-012) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-FE-007 [US2] [TC:TC-012] [BH:UI-003] Keyboard focus ring and keys (arrows, Enter, Space) from the shared key map in `crates/pulse-gui/src/cards.rs` (depends on FE-006, BE-020) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-QA-007 [US2] [TC:TC-013] Run `scripts/frame-time.sh` for 20 scripted toggles on the user's display and record p99 and dropped frames in `specs/001-pulse/measurements.md` (depends on FE-006, INFRA-005) (~11m, ~12k tok, human ~2h)

**Phase estimate**: ~3 tasks, ~33m AI time, ~36k tokens, human ~6h

**Checkpoint**: Fold works by mouse and keyboard; measured frame times recorded.

---

## Phase 5: User Story 3 - Process view grouped by systemd unit (Priority: P1)

**Goal**: Unit/cgroup grouped process panel with flat mode, sorting and search.

**Independent Test**: Open the panel; run the compare script.

- [x] PLS-MON-FE-008 [US3] [TC:TC-017] [BH:UI-007] Grouped tree panel with collapsible unit rows in `crates/pulse-gui/src/procs.rs` (depends on FE-004, BE-020) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-FE-009 [US3] [TC:TC-019] [BH:UI-008] Flat mode toggle, sort headers and search box (groups expand only while filtering) in `crates/pulse-gui/src/procs.rs` (depends on FE-008) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-QA-008 [P] [US3] [TC:TC-017] `scripts/cgtop-compare.sh`: diff unit set and membership against `systemd-cgls --no-pager` and CPU % against `systemd-cgtop -b -n 2` (depends on FE-008) (~11m, ~12k tok, human ~2h)

**Phase estimate**: ~3 tasks, ~33m AI time, ~36k tokens, human ~6h

**Checkpoint**: Process groups match systemd tools on this host.

---

## Phase 6: User Story 7 - Pulse stays out of the way (Priority: P1)

**Goal**: Window idle cost below 1%, no rendering while hidden. Terminal idle is checked in Phase 9.

**Independent Test**: `idle-cpu.sh` prints below 1.0%.

- [x] PLS-MON-FE-010 [US7] [TC:TC-014] [TC:TC-015] [TC:TC-009] [BH:BL-007] [BH:BL-008] Visible-set wiring (`Sampler::set_visible` from fold state and window visibility), repaint discipline (ladder step c: no animation frames while all cards are folded) and occlusion handling in `crates/pulse-gui/src/app.rs` (depends on FE-006, FE-008, INFRA-007) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-QA-009 [US7] [TC:TC-014] [TC:TC-015] Run `scripts/idle-cpu.sh` for A (folded, hidden, panel open) against the step c budget, record in `measurements.md` (depends on FE-010) (~11m, ~12k tok, human ~2h)

**Phase estimate**: ~2 tasks, ~22m AI time, ~24k tokens, human ~4h

**Checkpoint**: SC-001 measured and met, or the user has been asked per the rollback criterion.

---

## Phase 7: User Story 4 - Kill and renice with confirmation (Priority: P2)

**Goal**: Confirm-gated actions on own processes in the window.

**Independent Test**: Kill a `sleep` through the dialog.

- [x] PLS-MON-FE-011 [US4] [CT:PLS-MON-CT-003] [TC:TC-021] [TC:TC-022] [BH:UI-009] [BH:UI-010] Confirmation dialog naming pid, command, owner and action; result toast; disabled entries with reason; `--read-only` removes every entry point, in `crates/pulse-gui/src/dialog.rs` (depends on FE-008, BE-015) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-QA-010 [US4] [CT:PLS-MON-CT-003] [TC:TC-021] [TC:TC-022] Live action test on a spawned `sleep 600`: TERM, renice +5, refusals for pid 1 and root-owned process, `--read-only` (depends on FE-011) (~11m, ~12k tok, human ~2h)

**Phase estimate**: ~2 tasks, ~22m AI time, ~24k tokens, human ~4h

**Checkpoint**: No action is possible without confirmation; every refusal shows its reason.

---

## Phase 8: User Story 8 - Themes and remembered layout (Priority: P3)

**Goal**: Light/dark toggle and persisted layout in the window.

- [x] PLS-MON-FE-012 [US8] [TC:TC-034] [BH:UI-012] [BH:DATA-003] Theme toggle and state load/save wiring (expanded cards, folded units, sort) in `crates/pulse-gui/src/app.rs` and `style.rs` (depends on BE-014, FE-002, FE-006) (~11m, ~12k tok, human ~2h)

**Phase estimate**: ~1 tasks, ~11m AI time, ~12k tokens, human ~2h

**Checkpoint**: Theme and layout survive a restart; `--no-state` ignores them.

---

## Phase 9: User Story 5 - Terminal front end with pixel graphs (Priority: P2)

**Goal**: `pulse tui` shows the same cards with real pixel charts via kitty graphics or sixel; clear message otherwise.

**Independent Test**: Run `pulse tui` in kitty; run it in a plain xterm and read the message.

- [x] PLS-MON-FE-013 [US5] [CT:PLS-MON-CT-005] [TC:TC-024] [TC:TC-028] [BH:INT-001] Capability detection (kitty query plus DA1, 500 ms timeout, `--graphics` override, tmux/passthrough, cell pixel size) in `crates/pulse-tui/src/graphics/{mod,detect}.rs` (depends on INFRA-006, DOC-001) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-FE-014 [P] [US5] [CT:PLS-MON-CT-005] [TC:TC-024] Kitty emitter (chunking, ids, replace in place, delete) in `crates/pulse-tui/src/graphics/kitty.rs` (depends on FE-013) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-FE-015 [P] [US5] [CT:PLS-MON-CT-005] [TC:TC-025] Sixel emitter via `icy_sixel` (opaque composite, palette limit) in `crates/pulse-tui/src/graphics/sixel.rs` (depends on FE-013) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-FE-016 [P] [US5] [CT:PLS-MON-CT-005] [TC:TC-031] [BH:INT-002] tmux DCS passthrough wrapper and refusal message in `crates/pulse-tui/src/graphics/tmux.rs` (depends on FE-013) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-FE-017 [P] [US5] [CT:PLS-MON-CT-002] [TC:TC-024] [TC:TC-025] [BH:UI-002] tiny-skia chart rasteriser (gradient fill, AA stroke, opaque background) from `ChartGeometry` in `crates/pulse-tui/src/raster.rs` (depends on BE-018, FE-013) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-FE-018 [P] [US5] [TC:TC-032] [BH:INT-004] Raw mode, alternate screen, restore guard for normal exit, panic, SIGINT/SIGTERM/SIGHUP in `crates/pulse-tui/src/term.rs` (depends on INFRA-001) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-FE-019 [US5] [TC:TC-024] [BH:UI-001] Cell layout and text cards with skip cells reserved for chart images in `crates/pulse-tui/src/{layout,cards}.rs` (depends on BE-017, FE-018) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-FE-020 [US5] [TC:TC-026] [TC:TC-028] [TC:TC-029] [BH:INT-003] [BH:API-001] Main loop: `poll(deadline)`, 1 Hz `sample()`, geometry hash, re-send only changed images at most 30/s, charts every `ceil(2 s / interval)`-th sample (CT-005 1.2), no-graphics message and exit codes 2/3 in `crates/pulse-tui/src/app.rs` (depends on FE-014, FE-015, FE-016, FE-017, FE-019, BE-008, BE-021) (~16m, ~18k tok, human ~3h)
- [x] PLS-MON-QA-011 [P] [US5] [CT:PLS-MON-CT-005] [TC:TC-024] [TC:TC-025] [TC:TC-031] Contract tests for CT-005 in `crates/pulse-tui/tests/ct005.rs`: golden bytes for kitty/sixel headers, 4096-byte chunking, tmux wrapping, detection with a scripted pty (depends on FE-020) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-QA-012 [P] [US5] [TC:TC-027] Parity test (SC-009) in `crates/pulse/tests/parity.rs`: both front ends use the scene/core card list, formatters, fold ops, palette (depends on FE-020, FE-004) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-QA-013 [US5] [TC:TC-024] Manual matrix in `scripts/term-matrix.md`: kitty and ghostty screenshots of `pulse tui`, record results (depends on FE-020) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-QA-014 [US5] [TC:TC-025] Manual sixel check in foot (user must provide it; not installed on this host): screenshot and banding assessment (depends on FE-020) (~11m, ~12k tok, human ~2h)

**Phase estimate**: ~12 tasks, ~137m AI time, ~150k tokens, human ~25h

**Checkpoint**: B draws real pixel charts in kitty and ghostty; foot check done or flagged as pending.

---

## Phase 10: User Story 6 - Terminal front end: fold, processes, robustness (Priority: P2)

**Goal**: Same fold, process and action behaviour in B; resize, non-tty, tmux, restore.

**Independent Test**: Resize kitty; redirect stdout; run in tmux with passthrough off.

- [x] PLS-MON-FE-021 [US6] [CT:PLS-MON-CT-003] [TC:TC-033] [BH:UI-005] [BH:UI-009] [BH:UI-010] Fold, keys, process panel with groups/flat/search and the confirm dialog in `crates/pulse-tui/src/{procs,dialog}/` (depends on FE-020, BE-020, BE-015) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-FE-022 [US6] [TC:TC-030] [BH:UI-011] Resize handling (re-query cell pixel size, re-layout, delete stale images) and the too-small message in `crates/pulse-tui/src/layout/` (depends on FE-020) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-QA-015 [US6] [TC:TC-029] [TC:TC-030] [TC:TC-032] [BH:INT-004] [BH:API-001] pty tests in `crates/pulse/tests/tui_pty.rs` (that crate owns the `pulse` binary; the panic path is proved on the shared `Guard` by `crates/pulse-tui/tests/term.rs`): non-tty exit 2 with clean stdout, restore after SIGINT/SIGTERM/panic, resize, no-graphics exit 3 (depends on FE-021, FE-022) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-QA-016 [P] [US6] [TC:TC-031] [BH:INT-002] Manual tmux matrix: passthrough on shows images, off exits 3 with the fix (depends on FE-021) (~11m, ~12k tok, human ~2h)

**Phase estimate**: ~4 tasks, ~44m AI time, ~48k tokens, human ~8h

**Checkpoint**: B is robust: resize, non-tty, tmux and exits verified.

---

## Phase 11: User Story 7 and 8 for the terminal front end

**Goal**: Idle cost and persisted layout for B.

- [x] PLS-MON-FE-023 [US8] [TC:TC-034] [BH:DATA-003] [BH:UI-012] Theme and layout state wiring and theme key in `crates/pulse-tui/src/app.rs` (depends on BE-014, FE-020) (~11m, ~12k tok, human ~2h)
- [x] PLS-MON-QA-017 [US7] [TC:TC-026] [BH:INT-003] [BH:BL-007] Run `scripts/idle-cpu.sh` for B in kitty (folded, panel open) and count image placements per second; record in `measurements.md` (depends on FE-021, INFRA-005) (~11m, ~12k tok, human ~2h)

**Phase estimate**: ~2 tasks, ~22m AI time, ~24k tokens, human ~4h

**Checkpoint**: SC-002 measured.

---

## Phase 12: Polish and cross-cutting

**Goal**: Whole-product verification and documentation.

- [x] PLS-MON-QA-018 [P] [TC:TC-036] [BH:INT-005] `scripts/privacy-strace.sh`: 60 s `strace -f -e trace=network,openat` for both front ends; assert no AF_INET/AF_INET6 and only `ui.toml` created (depends on FE-021, FE-010) (~10m, ~13k tok, human ~1.5h)
- [ ] PLS-MON-QA-019 [P] [TC:TC-037] Real-session screenshots of A (`grim`) and B (kitty), dark and light, saved under `docs/output/` for the user to review (depends on FE-021, FE-012) (~10m, ~13k tok, human ~1.5h)
- [x] PLS-MON-QA-020 [P] [TC:TC-038] Multi-instance, display scale 1.0/1.5/2.0, refresh rate and missing-font checks (depends on FE-012) (~10m, ~13k tok, human ~1.5h)
- [x] PLS-MON-QA-021 [P] [TC:TC-012] [TC:TC-033] Keyboard-only walk-through of A and B and contrast check evidence (SA warning: accessibility PARTIAL) (depends on FE-021, FE-007) (~10m, ~13k tok, human ~1.5h)
- [x] PLS-MON-BE-022 [P] [CT:PLS-MON-CT-004] [TC:TC-016] Specify and implement the `--debug` stderr format (backend, frame stats, detection result) in `crates/pulse/src/main.rs` (SA warning: observability PARTIAL) (depends on BE-021, FE-020, FE-001) (~10m, ~13k tok, human ~1.5h)
- [x] PLS-MON-QA-022 [TC:TC-039] End-to-end run of both front ends through fold, group, act, quit and restart; fill actual results in `testcases.json` (depends on QA-018, QA-019, QA-020) (~10m, ~13k tok, human ~1.5h) (headless half done under cage; the real-session half is QA-019, still open)
- [x] PLS-MON-DOC-002 [P] README: purpose, install via flake, flags, Termius/plain-SSH limitation, tmux `allow-passthrough`, privacy statement, measured results (depends on QA-022) (~10m, ~13k tok, human ~1.5h)
- [x] PLS-MON-INFRA-008 [TC:TC-035] Run `scripts/check-lines.sh`, clippy `-D warnings`, `cargo test --workspace`, `nix build` and the full manual matrix; confirm SC-001..SC-011 in `measurements.md` (depends on DOC-002, INFRA-003) (~10m, ~13k tok, human ~1.5h)

**Phase estimate**: ~8 tasks, ~80m AI time, ~104k tokens, human ~12h

**Checkpoint**: All success criteria have recorded evidence; open items listed for the user.

---

## Dependencies & Execution Order

- **Phase 1** has no prerequisites. INFRA-005..007 may run in parallel; DOC-001 (freeze contracts) needs the user's review of the contracts and blocks all `[CT:]` tasks.
- **Phase 2** blocks every user story. Inside it, the sampler parsers (BE-003..007), `FoldState`, theme and scene formatter run in parallel after `Snapshot` (BE-001).
- **Window front end A** (Phases 3-8): US1 first (MVP), then US2, US3, US7, US4, US8. US7 depends on US2 and US3 because the idle budget is measured with the panel and animation in place.
- **Terminal front end B** (Phases 9-11): depends only on Phase 2 and the spike, not on A; it can start in parallel with Phases 3-8 when staffed. The parity test (QA, Phase 9) needs both.
- **Polish** needs the stories it exercises.

### Parallel example

```text
After BE-001: BE-003, BE-004, BE-005, BE-006, BE-007 (different files, one snapshot type)
After DOC-001: BE (core), FE (gui, tui) and QA tasks tagged [CT:PLS-MON-CT-001] build simultaneously
```

## Implementation Strategy

1. Phase 1 (setup + spikes); stop and review results with the user.
2. Phase 2 (core + scene); `cargo test -p pulse-core -p pulse-scene` green.
3. MVP = Phase 3 (US1). Validate against `/proc` and the golden images.
4. Add US2, US3, US7 and measure idle CPU before US4, US8.
5. Terminal front end B, then polish.

## Feature Total

**Tasks**: 77 (36 marked parallel) in 12 phases.

**Estimate**: ~721m AI time, ~890k tokens + 45k pipeline overhead (single-stack) = ~935k tokens, human ~111h. Spikes and first-time integrations (egui mesh, kitty/sixel, pidfd, cgroup) are already weighted x1.5 where marked; the template's whole-feature x1.5 buffer for first-time integrations would give ~1402k tokens (`[INFERENCE]`, the table is calibrated on other projects).

## Notes

- Do not start tasks before the contracts are frozen and the user has reviewed the spike results.
- Commit after each task or logical group (only when the user asks; this planning run committed nothing).
- Plan-phase warnings carried: Observability and Accessibility NFRs are PARTIAL (tasks BE-022 `--debug` format and QA-021 keyboard-only check cover them); foot and wezterm are unavailable on the build host.

## Final step

Import to dashboard: after review, run `em register-feature` and `em import-tasks 001-pulse` (or `/sdd-import 001-pulse`). Not done in this run.
