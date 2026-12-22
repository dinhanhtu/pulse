---
artifact: research
feature: 001-pulse
feat_code: MON
status: draft
spec_version: 1
created: 2026-12-21
updated: 2026-12-21
pipeline_version: 1.0.10
model: anthropic/claude-sonnet-5-5
---
# Research: pulse — toolkit, sampling, terminal graphics

**Date**: 2026-12-21 | **Spec**: `spec.md` | **Method**: crates.io API for versions/dates, context7 for egui and iced docs, host inspection (this machine). Anything not measured is marked `[INFERENCE]` or `to measure`; no number below was benchmarked.

## 1. Decision summary

| Question | Decision | Section |
|---|---|---|
| Toolkit for the window front end (A) | **egui / eframe 0.38 on wgpu**, charts as a custom anti-aliased `Mesh` | 2 |
| Chart geometry shared by A and B | New toolkit-free `pulse-scene` crate: monotone-cubic smoothing flattened to a polyline + fill polygon | 3 |
| B rasteriser | **tiny-skia 0.12** (CPU, anti-aliased, no GPU, no window) | 4 |
| B protocols | kitty graphics (preferred), sixel via `icy_sixel`; none -> message + exit 3 | 4 |
| B text layer | ratatui + crossterm; own small graphics module (no ratatui-image) | 4 |
| Sampling | hand-rolled `/proc` + `/sys` parsers on `rustix`; no `sysinfo`, no `procfs` | 5 |
| Binary layout | one `pulse` binary, `pulse tui` subcommand, Cargo features `gui` / `tui` | 6 |
| Packaging | Nix flake: dev shell + package with wrapped runtime libs | 7 |

## 2. Toolkit for A: egui vs iced (and two rejected options)

Versions at 2026-12-21 (crates.io): egui/eframe **0.38.1** (updated 2026-12-15), egui_plot 0.39.0, iced **0.14.0** (2025-12-07), wgpu 31.0.1, tiny-skia 0.12.0.

| Criterion | egui / eframe | iced | Verdict |
|---|---|---|---|
| Smoothness / idle | Immediate mode, but eframe repaints **reactively**: it renders only on input or after `Context::request_repaint()` / `request_repaint_after(d)` (smallest requested delay wins). `animate_bool_with_time` / `animate_value_with_time` request repaints **only while the animation is in progress** (context7, egui docs). This matches "no busy redraw loop". | Retained widget tree with an Elm-style update; redraw on events. `window::frames()` is a subscription that fires per redraw, so a continuous animation needs an explicit subscription that must be switched off at rest. | egui: simpler for damage-driven redraw |
| Anti-aliased area charts | `epaint::Mesh` lets us submit our own triangles with per-vertex colour. Anti-aliasing comes from a feathered outline strip (egui's own approach); fill via vertical strips with a vertex-alpha gradient, which is correct for concave outlines (egui's built-in filled `Path` assumes convex shapes). No MSAA required. | `canvas::Frame` with `Path` fill and `Stroke`; tessellated by lyon, gradient fills supported; AA by MSAA on the wgpu backend (a setting, costs memory) or the tiny-skia renderer. | Both can; egui gives direct vertex control |
| Animated expand/collapse | One line: `ctx.animate_bool_with_time_and_easing(id, expanded, 0.3, easing)` returns 0..1 and handles repaint. Collapsing headers are built in. | Possible with `Animation`/subscription and a custom widget; more boilerplate. [INFERENCE: needs a spike to confirm the cost] | egui |
| Wayland / Hyprland | winit-based, Wayland by default with an X11 fallback; no client-side decoration surprises on Hyprland beyond winit's. | winit-based, same. | tie |
| Binary size | `to measure`; egui+wgpu release builds are commonly in the 10-20 MB range after strip [INFERENCE]. | `to measure`; similar order [INFERENCE]. | tie (measured in spike INFRA-005) |
| Maintenance | 0.38.1 released 6 days before research; frequent releases, large community. Breaking changes every minor. | 0.14.0, a year old at research time; slower cadence. | egui, with the pin-and-upgrade cost accepted |
| Styling / calm look | Full control through `Visuals`, custom painting; fonts embeddable. | Themes and styling are strong. | tie |
| CPU fallback renderer | none first-party | `tiny-skia` renderer selectable (`ICED_BACKEND`) | iced advantage, not needed: B already proves a CPU path, and the user's machine has Vulkan |
| API weight | Light; one `update` function. | Heavier (messages, views, subscriptions). | egui for a 4-card app |

**Decision: egui/eframe with the wgpu backend.** Reasons, in order: (1) reactive repaint plus self-terminating `animate_*` map directly onto the idle <= 1% requirement (constitution IV); (2) custom `Mesh` painting gives exact control of the chart's anti-aliasing and lets A consume the same `ChartGeometry` B rasterises; (3) smallest code for the four-card UI; (4) active releases. **Accepted cost**: egui re-runs layout every frame it renders, and a per-sample slide animation can cost more CPU than the idle budget allows. That is the main risk (R1); mitigation is the early measurement spike and the ladder in the plan (shorter transition, 30 fps cap during transitions, ease-on-sample only).

**Rejected**: `egui_plot` (adds grid, legend, interaction chrome that the "calm" brief forbids, hard to restyle to soft area charts); `vello` 0.12.1 and a custom wgpu renderer (maximum control, but we would rebuild layout, text and input; far over the "simplicity" principle); GTK4/Slint (not asked for, heavier toolchain on NixOS, no shared render-model advantage). Stable toolkit risk: egui is pre-1.0; pin the minor version in `Cargo.lock`.

## 3. Shared render model and chart geometry

A needs vertices in logical pixels on the GPU; B needs the same shape in physical pixels on the CPU. The common, toolkit-free output is a **flattened polyline** (the top outline) plus the baseline: A builds strips and a feather from it, B strokes and fills a polygon from it. Rules (all in `pulse-scene`, tested without a display):

- Smoothing: **monotone cubic (Fritsch-Carlson)** interpolation, so a chart never overshoots above the data (a spline would invent peaks). Flatten with a fixed pixel tolerance (0.25 px).
- Interpolation phase `t` in [0,1): the right-most point slides from the previous sample to the new one; the series scrolls left by one step per sample over the transition.
- Auto-scale for rate charts (network, disk): ceiling = next "nice" value above the window maximum, with **hysteresis** (grow immediately, shrink slowly) and an eased scale value so the chart never jumps.
- Gaps: a sample gap produces separate polylines.
- Layout truth is per front end (pixels in A, cells in B) but the **card list, detail rows, value formatting, fold operations and palette tokens** have one definition (`pulse-scene` consumes the theme tokens from `pulse-core`). The parity test (SC-009) enumerates them.

## 4. Terminal front end (B)

### Protocol facts used
- **Kitty graphics protocol**: images are sent as APC (`ESC _ G ... ESC \`) with base64 payload in <= 4096-byte chunks (`m=1` continuation); an image id (`i=`) can be re-sent to replace it; placements can be deleted (`a=d`). Support is detected by sending a query (`a=q`) followed by a DA1 request (`CSI c`) and reading whether the graphics reply arrived before the DA1 reply (the usual pattern). Terminals: kitty, ghostty, wezterm (partial) implement it. [From protocol knowledge; confirmed against the installed kitty/ghostty only in the spike, task PLS-MON-INFRA-006.]
- **Sixel**: DA1 attribute `4` advertises sixel; pixel data is an escape sequence with run-length encoded 6-pixel columns and a palette (<= 256 colours); no alpha, so charts are composited over the card background colour. foot supports it. Re-drawing a region overwrites cells, so the cells under a chart must not be repainted by the text layer between image updates.
- **tmux**: images pass only with `allow-passthrough on` (DCS `tmux;` wrapper, ESC doubled) for the kitty protocol, or sixel when tmux is built with sixel support (3.4+) [INFERENCE: to verify in the spike]. Otherwise the images are dropped, so B must refuse with the exact fix.
- **Termius / plain SSH from a phone**: neither protocol is answered; B's detection times out after 500 ms and prints the "no graphics" message (FR-031). This is a documented risk (R5).

### Library choices
| Need | Options | Decision | Reason |
|---|---|---|---|
| Rasteriser | **tiny-skia 0.12** (CPU, AA, gradients, no deps beyond few), vello 0.12.1 (GPU, needs wgpu), resvg 0.51 (SVG, overkill), lyon (tessellation only) | tiny-skia | CPU only, so it runs in a terminal over any GPU state, deterministic for golden images, small. |
| Sixel encoding | **icy_sixel 0.7.0**, sixel-rs 0.5.1 (binds libsixel C lib) | icy_sixel | pure Rust, no C library on NixOS. Quality/speed `to measure`. |
| Kitty encoding | kitty-graphics-protocol 0.1.3 (young crate), own encoder | own encoder (~100 lines: base64 + chunking + ids + delete) | tiny surface, full control of ids/replace/tmux wrapping. |
| Text layer | **ratatui + crossterm 0.29**, raw crossterm | ratatui + crossterm | cell diffing for free; chart rectangles marked skip so text never overwrites an image. |
| Images in ratatui | `ratatui-image` 12.0.0 | **rejected** | it includes a halfblocks (character) fallback, which the brief forbids; own module is smaller than adapting it. Re-evaluate in the spike if the own encoder proves costly. |

### The no-protocol decision (recorded)
When neither protocol is available B prints a message and exits 3; it does **not** fall back to a character sparkline. The brief asked for pixels, not characters, and a degraded character chart would hide a misconfigured terminal (tmux, SSH). The message names the protocols tried and the likely cause (FR-025, FR-030, FR-031).

### Redraw policy for B
Charts only change when a new sample arrives (1 Hz) or the fold/resize state changes. [Amended by ADR-008: the images redraw every second sample, see CT-005 1.2; six charts every second cost 1.22-1.25 % idle.] So B re-renders and re-sends a chart image at most once per change, never above 30 per second, replacing by image id. There is no smooth slide in B (clarification C-3), so idle B cost is one render per second per visible chart: tiny-skia at ~600x120 px is `to measure` (INFERENCE: well under 1 ms) plus a kitty transfer of a few tens of KB (`to measure`; the kitty `t=f`/`t=s` shared-memory transmission could cut this, parked unless the budget fails).

## 5. Sampling

| Option | Verdict |
|---|---|
| `sysinfo` 0.40.5 | rejected: broad cross-platform surface we do not use, allocates per refresh, no cgroup grouping; we would still parse cgroup files ourselves. |
| `procfs` 0.18.0 | rejected: typed parsers are convenient but pull in more than the six files we need and give no control over reuse of buffers; sysfs/cgroup are not covered. |
| Hand-rolled parsers on `std::fs` + `rustix` | **chosen**: six small parsers (stat, meminfo, diskstats, net/dev, mountinfo, per-pid stat/statm/status), buffer reuse, fixture-testable, fewer dependencies. Cost: we own correctness; mitigated by fixture tests from real captured files. |

Sources and notes from this host: 16 logical CPUs; hwmon: nvme, acpitz, coretemp and a few more chips; `BAT0` and `AC` present; Intel iGPU `card1` with no `gpu_busy_percent` (GPU card hidden, E-1); `/proc/pressure/cpu` exists (candidate for a future calm "pressure" indicator, not in v1); `/sys/fs/cgroup/system.slice/{cpu.stat,memory.current}` are world-readable, so unit totals work without privileges; `systemd-cgls` and `systemd-cgtop` are installed for the acceptance comparison. Group CPU from `cpu.stat usage_usec` is what `systemd-cgtop` reports. btrfs multi-device filesystems repeat in `/proc/self/mountinfo`; dedupe by filesystem uuid / major:minor group.

Process actions: `rustix` 1.1.6 exposes `pidfd_open`, `pidfd_send_signal` and `setpriority`; combined with a start-time check this prevents hitting a reused pid. `nix` 0.32 is the alternative; rustix is lighter and already needed for `statvfs`.

## 6. One binary or two

| Option | Pros | Cons |
|---|---|---|
| **One `pulse` binary, subcommand `tui`, features `gui`/`tui`** | one thing to install and document; `pulse tui` is discoverable; a lean terminal-only build is possible (`--no-default-features --features tui`) which skips wgpu/winit | the default full binary carries both stacks; the window libs are dlopen'd so a missing Wayland lib only fails `pulse` (window), not `pulse tui` |
| Two bin targets | each binary smaller | two names, two packages, duplicated CLI parsing |

**Decision: one binary.** The window libraries are loaded lazily only when the window mode starts [INFERENCE: winit/wgpu dlopen at runtime; to verify], so `pulse tui` runs on a machine with no GPU libraries.

## 7. Nix and runtime libraries

winit and wgpu `dlopen` wayland, xkbcommon, X11 and vulkan at runtime, so a plain `cargo build` binary on NixOS fails with "no libwayland-client" unless the libraries are on `LD_LIBRARY_PATH` (or `nix-ld` provides them). Plan: a flake modelled on `~/Develop/dotmatrix/flake.nix` (nixos-unstable, `forAll` systems helper) with (a) `devShells.default`: rust toolchain, pkg-config, wayland, libxkbcommon, vulkan-loader, vulkan-tools, mesa (lavapipe for headless tests), X11 libs, `LD_LIBRARY_PATH = lib.makeLibraryPath [...]`; (b) `packages.default`: `rustPlatform.buildRustPackage` with `postFixup` using `patchelf --add-rpath` (or `wrapProgram --prefix LD_LIBRARY_PATH`) so the installed binary needs nothing from the environment. `programs.nix-ld` is the alternative for binaries built outside the flake (mention only, not required). Headless tests: `VK_ICD_FILENAMES` pointing to lavapipe (`lvp_icd.x86_64.json`) so wgpu finds a software Vulkan device with no display (`WAYLAND_DISPLAY` is not set in the agent shell on this host).

## 8. Risks found during research (feed the plan)

- R1 per-sample slide animation vs idle budget (egui frames cost). Spike first.
- R2 wgpu surface and occlusion behaviour on Hyprland: winit `Occluded` delivery is `[INFERENCE]`; if absent, A cannot pause rendering when hidden; fallback: stop requesting repaints when the surface is not receiving frame callbacks (egui/winit do not render without them). Verify in the spike.
- R3 sixel colour quantisation of soft gradients may band; mitigate with dithering options in `icy_sixel`, and by drawing sixel charts with fewer gradient steps. Look at it in foot (not installed here: the user must supply foot or a foot test, see open questions).
- R4 tmux sixel/passthrough differences.
- R5 Terminal images do not work over Termius or plain SSH from the phone: documented, message instead of garbage.
- R6 egui pre-1.0 API churn: pin versions.
- R7 `wezterm` kitty-graphics support is partial [INFERENCE]; tested only if installed. Not installed on this host (`which wezterm` empty); foot likewise.

## Spike results (Phase 1)

Full numbers, commands and machine state are in `spike-results.md`. Summary:

- R1: egui with a 350 ms slide on all four charts costs 3.5 to 3.9 % idle CPU (about 1.5 ms per rendered pass, 21 to 24 passes per second). Ladder steps a (250 ms) and b (30 fps cap) still fail at 2.8 % and 1.3 to 1.4 %. Step c (no animation while all cards are folded) passes at 0.30 to 0.33 %; an extra 15 fps cap variant passes at 0.81 %. Decision (user): step c; the 15 fps variant is not adopted. No repaint or ease frames while all cards are folded, the sparklines step once per sample, and only visible-expanded charts glide.
- R2: no occlusion signal from winit/egui on Wayland under cage, and a covered window kept rendering. Hyprland behaviour is unverified.
- R1 after Phases 7 and 8: folded idle 0.40 to 0.47 %, Processes panel open 2.16 to 2.18 % (one scan pass is 17 to 25 ms of CPU, 2 s floor). The user accepted the open panel as an exception to the 1.0 % limit (ADR-007; extended to B on 2026-12-22, B measured 1.60 to 1.63 %); numbers, load and conditions are in `measurements.md`.
- R3: sixel in foot looks right but has no alpha, so it needs the real terminal background colour. Banding was not judged closely.
- R4: tmux passthrough works for kitty and sixel with `allow-passthrough on`. Detection inside tmux must not stop at DA1, and the option must be read with `show-options -Apqv`.
- Binary size: egui+wgpu spike 12.3 MiB stripped, tui spike 0.9 MiB.
- Not installed or not tested: wezterm.
