---
artifact: plan
feature: 001-pulse
feat_code: MON
status: draft
spec_version: 1
created: 2026-12-21
updated: 2026-12-21
pipeline_version: 1.0.10
model: anthropic/claude-sonnet-5-5
---
# Implementation Plan: pulse — calm system monitor (window + terminal, one core)

**Branch**: `pls-mon-pulse` | **Date**: 2026-12-21 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/001-pulse/spec.md`

Data model: see data-model.md

Contracts: see contracts/

Reuse Table: none (no reusable elements) — greenfield repository, no code exists yet; `em inventory` has no graph to read (`graphify-out/graph.json` absent), so there is nothing to reuse or extend. Every new element is justified in the Complexity Tracking and Dependencies sections.

## Summary

Build `pulse` as a Cargo workspace of four crates plus a thin binary: `pulse-core` (sampling, history, cgroup grouping, process actions, fold state, theme tokens), `pulse-scene` (the one shared render model: cards, formatting, chart geometry, scale easing), `pulse-gui` (egui/eframe on wgpu, window front end A) and `pulse-tui` (ratatui + crossterm text layer, tiny-skia pixel charts sent through kitty graphics or sixel, front end B). Decisions from `research.md`: egui over iced; tiny-skia for B; hand-rolled `/proc` parsers on `rustix`; one binary with a `tui` subcommand and `gui`/`tui` Cargo features; message-and-exit when the terminal has no graphics. Delivery order is core first, then A, then B, with an early measurement spike because the idle-CPU budget is the constitution's non-negotiable rule.

## Technical Context

**Language/Version**: Rust stable (host has rustc 1.99.1), edition 2024

**Primary Dependencies**: eframe/egui 0.38 (wgpu), tiny-skia 0.12, ratatui + crossterm 0.29, icy_sixel 0.7, rustix 1.1, serde + toml (state file), clap (CLI). Versions from crates.io at research time; pinned in `Cargo.lock`.

**Storage**: in-memory ring buffers; one optional TOML file `$XDG_STATE_HOME/pulse/ui.toml` (see data-model.md)

**Testing**: `cargo test --workspace` against fixture `/proc`, `/sys`, cgroup snapshots; golden-image tests with a pixel tolerance; shell scripts for live measurements (idle CPU, frame time, cgtop comparison, strace privacy check); manual terminal matrix (kitty, foot, tmux)

**Target Platform**: Linux (cgroup v2), NixOS + Hyprland (Wayland) first, X11 fallback via winit; terminals: kitty, ghostty, wezterm (kitty graphics), foot (sixel)

**Project Type**: single-stack Rust workspace (library crates + one binary)

**Performance Goals**: idle CPU <= 1.0% of one core (A and B); A expand/collapse at display refresh; B <= 30 image updates/s; sample cycle <= 1 ms (no scan) / <= 20 ms (about 400 processes, scaled linearly); process scan every 2 s while the panel is open (CT-001 1.4); the 1.0 % limit is the folded state, the open panel is an accepted exception in both front ends (ADR-007)

**Constraints**: no network sockets, no telemetry, file <= 200 lines, no new dependency without justification, no `unsafe` outside a reviewed minimum

**Scale/Scope**: up to 3000 processes and 128 cores; 8 card types; 300-sample histories; about 45 source files

## Constitution Check

| Principle | Check | Result |
|---|---|---|
| I One core, thin front ends | `pulse-core` and `pulse-scene` have no toolkit dependency; `cargo tree` gate; parity test SC-009 | pass |
| II Calm over dense | no grid, folded by default, 4 cards at first sight | pass |
| III Real pixels | chart images in B, AA mesh in A, no sparkline fallback (decision recorded in research.md section 4) | pass |
| IV Cheap to run | lazy sampling, reactive repaint, measurement spike first, ladder below if over budget | pass for folded idle; open Processes panel is an accepted exception in both front ends (ADR-007) |
| V Read-only, local, private | strace network check, only `ui.toml` written, confirm-gated actions | pass |
| VI Spec-driven | spec -> plan -> tasks; review checkpoint before implementation | pass |
| VII Testable increments | fixture roots injected into the sampler; three phases each verifiable | pass |
| VIII Simplicity | no plugin system; hand-rolled parsers only for six files; no netlink | pass |

## Design Approach & Standards

Principles relied on (ids from `engineering_principles`): **CA-1** dependency rule (`pulse-core` <- `pulse-scene` <- front ends; inner crates never import outer), **CA-2** boundaries carry their own data (kernel text -> typed `Snapshot` in core; `Snapshot` -> `CardModel`/`ChartGeometry` in scene; those -> egui `Mesh` or tiny-skia `Pixmap`, three separate types), **CA-3** use cases explicit (`Sampler::sample`, `Actions::request/confirm`, `scene::cards`), **CA-4** each boundary above has a stated reason (contracts CT-001..005), **SOLID-S** one module per kernel source and per concern, **SOLID-D** front ends depend on the `Snapshot`/`CardModel` abstractions, **SOLID-I** `ImageSink` has three methods only, **distributed_design.monolith_first** (one process, no service boundary; Service boundary record: none, no service boundary is introduced), **testing.pyramid** (many fixture unit tests, few live scripts) and **testing.contract_tests** (each CT has a test that pins the signature and invariants), **twelve_factor.config/logs** (flags and env only; diagnostics to stderr). Deviation: none.

- **Solution fit (VIII)**: the smallest design meeting "two front ends, one core, one render model" is a library core plus a scene crate; the scene crate exists only because geometry, formatting and card definition would otherwise be written twice (a rule that exists twice is a defect, constitution I). Deliberately NOT built: plugin API, netlink, config language, remote access, per-group actions, per-process history charts, a software renderer for A.
- **Interface semantics (IX)**: contracts return typed `Result`s or exit codes: CT-001 never fails after construction (absent source = absent data); CT-003 `Reason` codes listed there; CT-004 exit codes 0/1/2/3/4/64; CT-005 `NoGraphics { reason }`. No HTTP.
- **C4 architecture (X)**: see `architecture.html` (Context / Container / Component).

### Pattern evaluation

| Pattern / Anti-pattern | Decision | Reason |
|---|---|---|
| Ring buffer (`Series<T>`) | APPLY | fixed memory for history regardless of run time (FR-003) |
| Immutable snapshot + `Arc` hand-off | APPLY | sampler thread and UI thread share no mutable state; lock-free reads (CT-001) |
| Strategy (`ImageSink`: Kitty / Sixel) | APPLY | two wire protocols behind one 3-method trait; chosen once at startup (CT-005) |
| Two-step command (`request` -> `Pending` -> `confirm`) | APPLY | makes a silent action unrepresentable in the type system (CT-003) |
| Adapter (scene -> egui Mesh, scene -> tiny-skia) | APPLY | the only place toolkit types appear |
| Observer / event bus | SKIP | a single wake callback is enough; a bus would be Spaghetti Event Handling |
| Plugin / trait-object registry for collectors | AVOID | Premature Generalization: collectors are a closed set of six; a plugin system is a stated non-goal |
| Generic "Monitor" base type | AVOID | God Object risk; each collector is a plain function returning its own sample type |
| Repository / DI container | SKIP | no persistence beyond one file; roots are plain constructor arguments for fixtures |
| Magic numbers (thresholds, durations) | AVOID | tolerances, 300 ms, 30 fps, 500 ms live as named constants with the spec ID in a comment |

## Project Structure

### Documentation (this feature)

```text
specs/001-pulse/
├── clarifications.md
├── spec.md
├── plan.md                 # this file
├── research.md             # toolkit comparison and decisions
├── data-model.md
├── architecture.html       # C4 diagram (from architecture.json)
├── architecture.json
├── contracts/PLS-MON-CT-001..005.md
├── sa-review.md
├── testcases.json
├── trace-matrix.md
└── tasks.md
```

### Source Code (repository root)

```text
Cargo.toml                      # workspace, lints (clippy -D warnings), release profile (lto, strip)
flake.nix  flake.lock           # devShell + package (FR-035)
crates/
├── pulse-core/src/
│   ├── lib.rs  snapshot.rs  history.rs  fold.rs  theme.rs  state.rs  config.rs
│   ├── sampler/{mod,cpu,mem,disk,net,sensors,battery,gpu}.rs
│   ├── procs/{mod,scan,cgroup,tree,cache,filter}.rs
│   └── actions.rs
├── pulse-core/tests/fixtures/{proc,sys,cgroup}/...      # captured real files
├── pulse-scene/src/
│   ├── lib.rs  cards.rs  detail.rs  format.rs  scale.rs  geometry.rs  smooth.rs  procrows.rs  keys.rs
├── pulse-gui/src/
│   ├── lib.rs  app.rs  cards.rs  chart_mesh.rs  procs.rs  dialog.rs  style.rs  frame_stats.rs  offscreen.rs
├── pulse-tui/src/
│   ├── lib.rs  app.rs  layout.rs  cards.rs  procs.rs  dialog.rs  raster.rs  term.rs
│   └── graphics/{mod,detect,kitty,sixel,tmux}.rs
├── pulse/src/main.rs           # clap CLI, mode dispatch, exit codes (CT-004)
scripts/{idle-cpu.sh,frame-time.sh,cgtop-compare.sh,privacy-strace.sh,term-matrix.md}
```

**Structure Decision**: a Cargo workspace with four library crates and one binary crate, so CA-1 is enforced by the crate graph (a toolkit import in `pulse-core` or `pulse-scene` does not compile because the dependency is not declared). Files stay under 200 lines by splitting per kernel source and per widget.

## Key technical decisions

1. **Toolkit A = egui/eframe (wgpu)**. Chart = custom `Mesh` of vertical strips from `ChartGeometry.outline` with a vertex-alpha gradient and a 1.5 px feathered top edge (anti-aliasing without MSAA). Details and alternatives: research.md section 2.
2. **Frame loop A**: eframe reactive mode. The sampler thread calls `ctx.request_repaint()` per snapshot. Idle ladder step c (user decision, spike R1): while every card is folded there is no animation at all, each sparkline steps once per sample and the app is idle until the next one. Only visible-expanded charts glide: each snapshot starts a 350 ms ease (`phase` 0 -> 1) via `animate_value_with_time`, and egui schedules repaints only while it runs. Expand/collapse uses `animate_bool_with_time_and_easing(0.3 s)`. `--reduce-motion` sets both to 0 s.
3. **Idle-budget ladder (R1), decided: step c.** The measured result (3.5 to 3.9 % base, 1.3 to 1.45 % at steps a+b, 0.30 to 0.33 % at c) is in `spike-results.md`. The extra 15 fps glide variant is not adopted. The original ladder, applied in order until SC-001 held: (a) shorten the sample ease to 250 ms; (b) cap transition repaints to 30 fps with `request_repaint_after(33 ms)`; (c) ease only the focused/visible-expanded charts, the others step on the sample; (d) drop the slide and redraw once per sample. Each step is a one-line change to `frame_stats`-reported behaviour; the choice is recorded in the plan notes after the spike. If (d) still exceeds the budget: stop and ask the user (rollback criterion in the spec). Outcome after Phases 7 and 8: folded idle is 0.40 to 0.47 %. The open Processes panel costs 2.16 to 2.18 % because a scan pass is 17 to 25 ms of CPU; the user accepted that as an exception, with the 2 s floor kept (ADR-007).
4. **Frame loop B**: single thread; `crossterm::event::poll(until_next_deadline)` where the deadline is the next 1 Hz sample or a pending resize/input; no animation. On each sample: `Sampler::sample()`, build `CardModel`s, rebuild the text on every sample, and on every `ceil(2 s / interval)`-th sample (and at once on resize, theme or fold change) rasterise the charts whose geometry hash changed and `ImageSink::place` them (CT-005 1.2), flush ratatui cells (chart rectangles are `skip` cells so text never overwrites an image).
5. **B pixel pipeline**: `pulse-scene::chart_geometry` at physical pixel size (cell rect x `cell_px`) -> tiny-skia: fill polygon with the accent gradient, stroke outline (AA on), composite on the card background (opaque, required for sixel) -> RGBA -> `ImageSink`. Same `Palette` tokens as A (SC-009).
6. **cgroup grouping**: read each pid's `/proc/<pid>/cgroup` (cached by pid + start time), build the tree from the paths, take group totals from `cpu.stat usage_usec` deltas and `memory.current` (the `systemd-cgtop` source), fall back to summed process values when a controller file is missing (BL-003). Unit display name = last path component.
7. **Actions**: CT-003. Only `confirm()` touches the system. `pidfd_open` then compare start time then `pidfd_send_signal`; renice via `setpriority` on the verified pid with a nice value above the current.
8. **Binary**: `pulse` with features `gui` (default) and `tui` (default). The window path is compiled only with `gui`; with it absent `pulse` (no subcommand) prints that this build is terminal-only. Window libraries are loaded lazily so `pulse tui` runs with no GPU libraries [INFERENCE: verify in task PLS-MON-INFRA-007].
9. **State**: `state.rs` reads/writes `ui.toml` atomically; corrupt files are ignored and untouched (DATA-003).
10. **No-graphics policy**: message + exit 3 (research.md section 4).

## Nix flake and dev shell

Modelled on `~/Develop/dotmatrix/flake.nix` (nixos-unstable input, `forAll` over systems, `packages`/`devShells`).

- `devShells.default`: rust toolchain (rustc, cargo, clippy, rustfmt), `pkg-config`, `wayland`, `libxkbcommon`, `vulkan-loader`, `vulkan-tools`, `mesa` (lavapipe for headless GPU tests), `xorg.libX11 libXcursor libXi libXrandr` (X11 fallback). Because winit and wgpu `dlopen` these at runtime, set `LD_LIBRARY_PATH = lib.makeLibraryPath [...]` and `VK_ICD_FILENAMES` to the lavapipe ICD json for the headless render test; plain `cargo build` outside the shell finds no libwayland and the window fails with exit 4 and a message naming the library.
- `packages.default`: `rustPlatform.buildRustPackage` (`cargoLock.lockFile`), `nativeBuildInputs = [ pkg-config makeWrapper ]`, `postFixup` with `wrapProgram $out/bin/pulse --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath libs}` (or `patchelf --add-rpath`). A second output attribute `packages.pulse-tui` builds with `--no-default-features --features tui` and needs no GPU libraries.
- `nix-ld`: only for running prebuilt binaries outside the flake; documented, not required.
- Verified-not-assumed: none of the above has been built on this host yet; task PLS-MON-INFRA-002 builds it.

## Test and verification strategy (maps spec success criteria)

| SC | Method | Where |
|---|---|---|
| SC-001, SC-002 idle CPU | `scripts/idle-cpu.sh`: 60 s, read `/proc/<pid>/stat` utime+stime delta / `CLK_TCK`, fail > 1.0%; A on the user's Wayland session, B in kitty and foot; all cards folded (open panel, either front end: ADR-007) | live, user's session |
| SC-003 frame time | `frame_stats.rs` records frame intervals during 20 scripted toggles; `scripts/frame-time.sh` prints p99 and dropped count | live |
| SC-004 history accuracy | fixture tests are exact; live: a scripted 60 s load (one `yes > /dev/null` pinned core, an `iperf`-free local file copy for disk) compared with an independent read | fixtures + live |
| SC-005 cgroup | fixture tree exact; `scripts/cgtop-compare.sh` diffs the set and membership with `systemd-cgls --no-pager` and CPU % with `systemd-cgtop -b -n 2` | fixtures + live |
| SC-006 visual | golden PNGs of the overview (dark, light) from the tiny-skia path in CI; A via egui-wgpu offscreen on lavapipe (`offscreen.rs`) with readback and pixel diff; plus manual real-session screenshots (`grim`) of A and of B in kitty | headless + manual |
| SC-007 B matrix | captured escape stream test (golden bytes for kitty and sixel headers, chunking), pty tests for non-tty (exit 2), no protocol (exit 3), resize, restore-on-exit; manual kitty, foot, tmux on/off | tests + manual |
| SC-008 privacy | `scripts/privacy-strace.sh`: `strace -f -e trace=network,openat -- pulse` for 60 s | live |
| SC-009 parity | test enumerates the card ids, fold ops, formatters and palette tokens re-exported by both front end crates and asserts they are the scene/core items | unit |
| SC-010 start-up | timestamp from process start to first frame / first image with `--debug` | live |
| SC-011 actions | unit tests for every `Reason`; one live test on a spawned `sleep 600` | unit + live |

Foot and wezterm are not installed on this host; the sixel and wezterm rows need the user to install them or to run the matrix on another machine (open question for the user). The agent shell has no `WAYLAND_DISPLAY`, so live GUI rows run in the user's session; headless rows use lavapipe.

## Phases

0. **Setup + spikes** (flake, workspace, the three early measurements that decide risks): flake and CI-less scripts; egui idle/animation CPU spike (R1); wgpu occlusion on Hyprland (R2); kitty and sixel round-trip in kitty and foot-or-equivalent (R3, R4).
1. **Core + scene** (foundational, blocks everything): samplers, history, procs, cgroup tree, actions, fold, theme, state; scene cards, formatting, geometry, scale; fixtures.
2. **Window front end A**: US1, US2, US3, US4, US7(A), US8(A).
3. **Terminal front end B**: US5, US6, US7(B), US8(B).
4. **Polish and QA**: measurements vs SC, docs, packaging.

## Dependencies (each justified: constitution "no new dependency without justification")

| Crate | Version | Why | Alternative rejected |
|---|---|---|---|
| eframe / egui | 0.38.1 | window, input, reactive repaint, animation helpers | iced 0.14 (heavier model), vello (build our own toolkit) |
| tiny-skia | 0.12.0 | CPU anti-aliased rasteriser for B and golden images | vello (needs wgpu), own rasteriser |
| ratatui, crossterm | latest 0.29 (crossterm) | text layer, cell diff, raw mode, events | raw escape codes (reimplements diffing) |
| icy_sixel | 0.7.0 | pure-Rust sixel encoder | sixel-rs (C library) |
| rustix | 1.1.6 | `statvfs`, `pidfd_open`, `pidfd_send_signal`, `setpriority`, `kill` without libc `unsafe` | nix 0.32 (heavier), raw libc (unsafe) |
| serde + toml | current | state file | hand-rolled TOML (error-prone) |
| clap | current | CLI | hand-rolled parser |
| (dev) image/png via tiny-skia | included | golden PNG IO | extra crate |

Not used: sysinfo, procfs, ratatui-image, egui_plot, tokio (no async runtime needed), any HTTP crate (FR-039).

## Risks and mitigations

| # | Risk | Mitigation |
|---|---|---|
| R1 | per-sample slide animation exceeds the 1% idle budget | spike first; ladder in key decision 3; rollback criterion in spec; closed: folded idle passes, open panel accepted exception for A and B (ADR-007) |
| R2 | no occlusion signal on Hyprland, so A renders while hidden | spike; if missing, rely on frame callbacks (no callback, no render); record result |
| R3 | sixel banding on soft gradients | dithering in icy_sixel, fewer gradient steps for sixel; look at foot |
| R4 | tmux passthrough/sixel differences | detect and refuse with the exact fix; matrix test |
| R5 | no terminal images over Termius/SSH from the phone | message naming the cause, exit 3 (FR-031); documented in README |
| R6 | egui API churn | pin the minor version; upgrade in a dedicated change |
| R7 | live checks need a GUI session, foot and wezterm that are not on this host | tasks mark them manual; open question to the user |
| R8 | NixOS runtime libraries missing | flake wrapper; clear exit-4 message |

## Complexity Tracking

| Decision | Why needed | Simpler alternative rejected because |
|---|---|---|
| Separate `pulse-scene` crate | geometry, formatting, cards must be defined once for A and B (constitution I) | putting them in `pulse-core` would drag drawing concepts into the sampler crate and blur CA-1; putting them in each front end duplicates them |
| Own kitty/sixel emitters instead of `ratatui-image` | no halfblocks (character) path, control over ids, replacement, tmux wrapping | ratatui-image includes a character fallback the brief forbids |
| Hand-rolled `/proc` parsers | six small parsers, buffer reuse, fixture-testable, fewer dependencies | `sysinfo`/`procfs` bring surface we do not use and no cgroup support |
| `gui`/`tui` Cargo features | lean terminal-only build, runs without GPU libraries | two binaries duplicate CLI and packaging |
| Quality bar of 200 lines per file | constitution rule | one big module per crate would be easier to write and harder to review |
