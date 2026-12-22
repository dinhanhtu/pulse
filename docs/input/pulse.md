# pulse — a calm, beautiful system monitor (window app + terminal app, one core)

## Problem

btop and htop are dense. They draw graphs with characters (braille/block glyphs), so charts look
jagged and steppy, the screen is a wall of numbers, and nothing is ever folded away. The user wants the same
information with less noise: a few soft cards, real anti-aliased pixel graphics, smooth motion, and
sections that fold. It must also be cheap: a monitor that burns CPU while you look at CPU is wrong.

## Goal

`pulse`: a Linux system monitor that is moderate (calm, uncluttered), more beautiful and smoother than
btop, with two front ends that share ONE core and ONE render model:

- **A. Window front end** — a native GPU window (Rust, wgpu through egui or iced; the plan chooses and
  justifies after a short comparison on smoothness, anti-aliased area charts, animated expand/collapse,
  Wayland/Hyprland support, binary size, maintenance).
- **B. Terminal front end** — draws the SAME charts as real anti-aliased pixel graphics, sent to the terminal as
  images using the kitty graphics protocol, with a sixel fallback, for terminals that support them (kitty,
  ghostty, wezterm; foot via sixel). Text (labels, numbers, process rows) stays ordinary terminal text; the
  graphs are never made of characters. If the terminal supports neither protocol, B says so clearly
  (a helpful message and a non-zero exit); it does not fall back to character graphs. The plan records this
  decision.

Name: `pulse`. Both front ends use the same cards, the same collapse behaviour and the same palette. B
renders the same chart geometry into a pixel buffer (e.g. tiny-skia) and sends it as an image; A draws it
with the GPU toolkit. One binary `pulse` with a mode (e.g. `pulse` = window, `pulse tui` = terminal) or
two bin targets in one workspace: the plan decides.

## Design points

- **Calm by default**: a few cards (CPU, memory, disk, network; GPU, temperature, battery only if cheaply
  available), each with a soft area chart, no grid clutter, a restrained palette, light and dark themes.
- **Fold / collapse**: click or keyboard expands a card into detail (per-core CPU, per-disk, per-interface).
  In the window this is animated (expand/collapse); in the terminal it is cell-granular.
- **Collapsible process view**: group processes by systemd unit / cgroup (a better fit for NixOS than
  htop's raw tree). A group is collapsed to one row with summed CPU and memory and expands to its
  children. A flat sortable list is also available. Search/filter. Kill and renice with confirmation:
  signals only for the user's own processes, never silently.
- **Cheap to run**: sample about 1 Hz and interpolate the drawing so it animates smoothly at the display refresh
  (A) or at <= 30 fps (B); pulse itself stays near 0-1% CPU when idle; render only when something changes
  or animates (no busy redraw loop); low memory.
- **Architecture**: one core crate (sampling via procfs/sysinfo, cgroup v2, /sys for temperatures and
  disks, /proc/net or netlink for network; a clean data model; history ring buffers; cgroup grouping;
  process actions; the fold/collapse state model; theme) and one render model, plus two thin front end
  crates (A and B). The core must not know about any toolkit.
- **Platform**: Linux only for v1. NixOS/Hyprland is the primary target; Wayland first, the X11 fallback is
  whatever the toolkit gives. The plan includes a Nix dev shell / flake note (wgpu needs vulkan and
  wayland libraries; mention nix-ld / devShell needs).
- **Privacy and safety**: read-only by default, no network access, no telemetry.

## Scope (v1)

In: core crate; render model; window front end (A); terminal front end (B) with kitty graphics and sixel;
cards; fold/collapse; cgroup-grouped and flat process views; search; kill/renice with confirmation;
light and dark themes; Nix flake.

## Non-goals (v1)

Remote monitoring, plugins, Windows and macOS, a web UI, an alert/notification system. Character-drawn
graphs in the terminal front end.

## Acceptance themes

1. Idle CPU of pulse itself below about 1%, measurable (both front ends).
2. A: 60 fps animation of expand/collapse without frame drops on this machine.
3. History graphs are correct against `/proc` numbers within a stated tolerance.
4. cgroup grouping matches `systemd-cgls` / `systemd-cgtop` for the same moment.
5. A screenshot-based visual check.
6. B: the graph is pixels; works in kitty and in foot (via sixel); redraws only changed regions or at
   <= 30 fps; idle CPU still below about 1%; correct behaviour when the terminal is resized and when stdout
   is not a tty; inside tmux either passthrough works or a clear message is shown.

## Constraints

- Rust. No network access, no telemetry, no cloud calls.
- NixOS host: the build must work from a flake dev shell; runtime libraries (vulkan, wayland, xkbcommon) must
  be found when the binary is run from the dev shell and when packaged.
- Terminal image support does not work over Termius or plain SSH from the phone (the terminal there is
  not a graphics terminal); B must say so instead of printing garbage.

## Open questions (defaults taken in the spec, user may override)

1. Are process actions (kill/renice) on by default behind a confirmation dialog, or opt-in with a flag?
   Default taken: on, always confirmed; `--read-only` removes them.
2. Should fold state and theme persist between runs (a small file under `$XDG_STATE_HOME/pulse/`)?
   Default taken: yes, local file only.
3. Should B animate expand/collapse? Default taken: no (cell-granular, instant).
4. Group-level actions (signal a whole unit)? Default taken: not in v1; actions are per process.
5. Should the GPU card be shown on this Intel laptop (no cheap utilisation counter without privileges)?
   Default taken: show only when a utilisation counter is readable without privileges.
