# Spike results (Phase 1)

Measured on the development host, not on a quiet reference machine. Everything below was run under a private
headless `cage` compositor (`scripts/headless-cage.sh`), never on the user's Hyprland session.

## Machine state

- NixOS, 16 CPUs, an Intel integrated GPU. rustc 1.99.1, eframe 0.38.1, wgpu 30.0.2, winit 0.30.13, cage 0.3.1, tmux 3.8, ghostty 1.4.0, foot 1.28.0 (from the pinned nixpkgs, not installed on the host), kitty (host install).
- The host was busy with other work throughout: loadavg 22 to 91, `/proc/pressure/cpu` some avg10 18 to 83. Each result lists its own load.
- GPU adapter: wgpu's choice was not logged. Mesa thread names in the process (`gdrv0`, `traceq0`) point at the Intel driver, not lavapipe [INFERENCE]. No GPU number here claims to be representative of a real desktop session.
- CPU time is the process's own utime+stime from `/proc/<pid>/stat` (CLK_TCK 100) over 60 s after a 10 s settle. Load does not enter the figure, but contention can still inflate CPU time a little. The per-pass cost stayed at 1.3 to 1.7 ms from load 90 down to load 22, so the effect is small.

## INFRA-005: R1 idle CPU of egui (`crates/pulse-gui/examples/idle_spike.rs`)

Scene: 4 cards, each a 300-point mesh area chart, a 1 Hz sample slides each chart, one animate_bool expand per card.
Command: `PULSE_APP_LD=<dev shell LD_LIBRARY_PATH> scripts/idle-ladder.sh ~/.cache/pulse-target/release/examples/idle_spike <step>`
(wraps `scripts/idle-run.sh` and `scripts/idle-cpu.sh`). Limit 1.0 %.

| Step | Flags | Idle CPU (60 s) | Passes/s | Load at start..end | Result |
|---|---|---|---|---|---|
| base | `--ease-ms 350` | 3.868 %, 3.501 % | 21 to 24 | 78..87, 38..26 | fail |
| a | `--ease-ms 250` | 2.844 % | 13 to 18 | 85..91 | fail |
| b | `--ease-ms 250 --cap-fps 30` | 1.446 %, 1.348 %, 1.296 % | 9 to 10 | 85..80, 46..35, 30..22 | fail |
| e (extra) | `--ease-ms 250 --cap-fps 15` | 0.814 %, 0.815 % | 6 | 38..26, 25..25 | pass, thin margin |
| c | `--step-collapsed` (b plus no ease while all cards are folded) | 0.332 %, 0.300 % | 2 | 75..51, 25..21 | pass |
| d | `--ease-ms 0` (redraw once per sample) | 0.349 % | 2 | 65..76 | pass |

- A first run of step c gave 1.746 %. That run was invalid: the spike still requested animation frames while every card was folded. Fixed, then re-run as shown.
- Cost is about 1.3 to 1.7 ms of CPU per rendered pass (the `ui()` closure itself is 0.27 ms mean), so idle CPU is almost entirely passes per second. Under 1.0 % means at most about 6 passes per second.
- The first plan-ladder step that passes is **c**. With all cards folded (the TC-014 case) c and d are the same: the sparklines step once per second instead of gliding, and only expanded charts glide. Step e keeps a glide on folded charts at 15 fps, passes at 0.81 %, and is not on the plan's ladder. The slide is about 3 px per sample at 900 px, so 15 fps loses little. That is a design choice for the user.
- Frame time during expand/collapse (toggle every 2 s, 350 ms ease, `--log-frames`, `scripts/frame-time.sh`): frames=965 mean 16.10 ms, p95 17.32 ms, p99 22.18 ms, max 231.91 ms. The cage output runs at about 60 Hz. `ui()` cost: mean 0.27 ms, p95 0.36 ms, max 11.19 ms. The 231.9 ms maximum is a single outlier and was not investigated.
- Binary size (release, stripped, thin LTO): `idle_spike` 12,896,080 bytes (12.3 MiB); `graphics_spike` 926,744 bytes.

## INFRA-006: R3/R4 kitty, sixel, tmux (`crates/pulse-tui/examples/graphics_spike/`)

Detection and escape format were first checked with a fake terminal on a pty (`/tmp` harness, not kept): kitty reply gives Kitty, DA1 attribute 4 gives Sixel, plain DA1 exits 2, a silent terminal exits 2 after 500 ms; the kitty stream was 125 chunks of at most 4096 bytes, `m=1` then `m=0`, 384,000 payload bytes for 600x160 RGBA, 46,191 partially transparent pixels (real anti-aliasing).
Real terminals were screenshotted with `grim` against the private cage output.

| Terminal | Detected | Chart drawn | Notes |
|---|---|---|---|
| kitty | Kitty, 27 ms | yes, anti-aliased gradient area plus smooth 2 px stroke | alpha kept |
| ghostty 1.4.0 | Kitty, 0 ms | yes, same image, fades into the terminal background | alpha kept |
| foot 1.28.0 | Sixel, 53 ms | yes | no alpha in sixel: chart is flattened over a fixed colour, so a darker box shows against the foot background. `SixelSink` needs the real terminal background colour (CT-005 already takes `bg`) |
| kitty inside tmux 3.8, passthrough on | Kitty, 1 ms | yes (after the fix below) | image lands at the outer terminal's top left, not tied to the tmux pane |
| kitty inside tmux, passthrough off | exit 3 with the fix message | none | as INT-002 requires |
| foot inside tmux, passthrough on | Sixel, 500 ms | yes | detection waits the full 500 ms because no kitty reply ever arrives |
| wezterm | not tested | | not installed; pending for the user |

Findings that changed the design:
1. Inside tmux, tmux answers DA1 itself before the outer terminal's passthrough reply arrives. The first version stopped at DA1, chose Sixel and left the kitty reply as stray text on screen. The wait must ignore DA1 inside tmux. CT-005's detection row was amended before freezing.
2. `tmux show-options -pqv allow-passthrough` reads empty for an inherited value, so passthrough looked off when it was on. `-Apqv` is required.
3. tmux 3.8 itself reports sixel in DA1 (`?1;2;4c`) even when the outer terminal is kitty, which cannot draw sixel. In tmux the sixel verdict is therefore weak evidence [INFERENCE from one test].
Not verified: terminal resize, image delete/replace (`a=d`, re-send by `i=`), tmux window switching with an image on screen, SSH, Termius.

## INFRA-007: tui without GPU libraries, and R2

- `cargo tree -p pulse --no-default-features -F tui -e normal` contains none of eframe, egui, wgpu, winit, ash, wayland-client, x11rb. The `gui` feature tree contains none of ratatui, icy_sixel, tiny-skia.
- `graphics_spike` (built on the tui stack crates, ldd: libgcc_s, libm, libc only) ran with `LD_LIBRARY_PATH` unset: detection and a full kitty draw worked, and `/proc/<pid>/maps` while it ran showed no wayland, vulkan, xkbcommon, EGL, GL or X11 library. `strings` finds none of those names.
- The Nix `pulse-tui` build (empty `main()`) had the same two NEEDED libraries.
- Limits: `main()` is still empty and `graphics_spike` does not use ratatui, so "`pulse tui` starts" is shown for the tui stack's dependencies, not for the real command. TC-035's `pulse --help` / `pulse tui --help` steps cannot run until the CLI exists (BE-021).
- R2, winit occlusion: under cage a second full-screen kitty window covered the egui window (checked with a grim screenshot) and the egui app kept rendering at 24 passes/s, the same as before and after (`scripts/cover-test.sh`). `ViewportInfo` reported `visible=None occluded=None minimized=Some(false)` for the whole run, so winit 0.30 on Wayland gives egui no occlusion signal in cage. Whether Hyprland stops frame callbacks for a hidden surface, and so stops eframe, is not testable without touching the real session and is **pending for the user** (steps in the report).
