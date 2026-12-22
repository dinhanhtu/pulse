---
artifact: spec
feature: 001-pulse
feat_code: MON
status: draft
spec_version: 3
created: 2026-12-21
updated: 2026-12-21
pipeline_version: 1.0.10
model: anthropic/claude-sonnet-5-5
---
# Feature Specification: pulse — calm system monitor (window + terminal, one core)

**Feature Branch**: `pls-mon-pulse`

**Feature Code (FEAT)**: `MON`

**Created**: 2026-12-21

**Status**: Draft

**Input**: User description: "A system monitor like btop/htop, but calmer, more beautiful, smoother. Real anti-aliased pixel graphs, never characters. Fold/collapse. Two front ends sharing one core and one render model: A) native GPU window (Rust, wgpu via egui or iced), B) terminal front end using kitty graphics with sixel fallback. Linux only, NixOS/Hyprland first. Read-only, no network, no telemetry." (docs/input/pulse.md)

## Product Frame

- **Problem**: btop/htop are dense and draw charts from characters, so graphs are steppy and the screen is a wall of numbers. The user wants the same facts with less noise, real pixel graphs, motion that is smooth, and sections that fold. (docs/input/pulse.md:3-8)
- **Success metric and how it is measured**: (1) pulse's own idle CPU <= 1.0% of one core, measured by sampling `/proc/<pid>/stat` ticks over 60 s (SC-001, SC-002), with all cards folded; the Processes panel open is an accepted exception for both front ends, 2.16 to 2.18 % measured in the window and 1.60 to 1.63 % in the terminal front end (ADR-007); (2) expand/collapse in the window holds the display frame rate (SC-003); (3) numbers shown agree with an independent `/proc` read and with `systemd-cgtop` (SC-004, SC-005); (4) the user, on the real machine, prefers it to btop for the glance case (informal; not a gate).
- **Cheaper alternative considered**: (a) theme btop: still characters, no animation, no fold of process groups by unit. (b) GNOME Resources / Mission Center: GTK apps with pixel graphs, but no terminal mode, not unit-grouped, not "calm" by design. (c) A single front end only (window): cheaper, rejected by the user, who asked for both. Rejected because (a) and (b) do not meet the stated goal.
- **Rollback / rewrite criterion**: if the idle budget (SC-001/SC-002) cannot be met [decided by the user: idle is all cards folded and the open panel is an accepted exception for both front ends, ADR-007] after the optimisation task (PLS-MON-INFRA-005 spike) the continuous-slide animation is dropped in favour of an ease-on-sample transition; if it is still missed, stop and ask the user (the budget is a constitution rule, not negotiable by the implementer). If graphics protocol detection fails in kitty or foot, B is not shipped as working; the user decides.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Calm overview cards in the window (Priority: P1)

As a desktop user, I want a window of a few soft cards (CPU, memory, disk, network, plus temperature and battery when present) each with a smooth anti-aliased area chart, so that I can read the machine's state at a glance without clutter.

The window opens to one card per resource, a big current value, a short subtitle, and a soft area chart of the last few minutes. No grid, no tick clutter, a restrained palette.

**Why this priority**: it is the product. Without cards and charts nothing else matters, and it exercises the whole core (sampling, history, render model).

**Independent Test**: launch `pulse` on a Wayland session; four cards appear within 500 ms of the first frame, values match `/proc` readings taken at the same moment within tolerance, charts are drawn as pixels (a zoomed screenshot shows no glyph-built graph).

**Acceptance Scenarios**:

1. **Given** a running machine with a battery and `coretemp`, **When** pulse starts, **Then** CPU, memory, disk, network, temperature and battery cards are shown, and no GPU card is shown when no unprivileged utilisation counter is readable.
2. **Given** pulse has run for 3 minutes, **When** a CPU burner runs on one core for 20 s, **Then** the CPU card's chart rises smoothly to about one core's share of total and falls back after, and the current value agrees with an independent reading within 1 percentage point.
3. **Given** the network card, **When** the default route interface transfers data, **Then** the rate shown agrees with `/proc/net/dev` deltas over the same interval within 5%, and the chart's vertical scale eases (does not jump) as the peak changes.
4. **Given** a laptop without a battery or a hwmon temperature sensor, **When** pulse starts, **Then** those cards are absent and no error is shown.

---

### User Story 2 - Fold and expand cards (Priority: P1)

As a desktop user, I want to click or press a key to expand a card into detail and fold it back, so that the calm default stays calm and detail is one gesture away.

Expanded CPU shows per-core charts and frequency; memory shows used/cache/swap split; disk shows per-device throughput and free space per mount; network shows per-interface rates. In the window the expansion is animated.

**Why this priority**: "simple, with fold/collapse" is a headline requirement and the shared fold model is what makes both front ends behave identically.

**Independent Test**: expand and collapse each card by mouse and by keyboard; the shared fold model reports the state; the window animates the transition in about 300 ms.

**Acceptance Scenarios**:

1. **Given** the overview, **When** the user clicks the CPU card header, **Then** the card expands with an eased animation (about 300 ms) to show one chart per logical core and the frequency, and the cards below move smoothly out of the way.
2. **Given** an expanded card, **When** the user presses `Enter`/`Space` on the focused card or the same click again, **Then** it folds back with the reverse animation.
3. **Given** the keyboard only, **When** the user uses arrow keys/`Tab` and `Enter`, **Then** every card can be focused, expanded and collapsed without a pointer, and focus is visibly marked.
4. **Given** the disk card with several block devices, **When** expanded, **Then** each device shows throughput and each mounted filesystem shows used/free, with a btrfs multi-device filesystem listed once.

---

### User Story 3 - Process view grouped by systemd unit (Priority: P1)

As a NixOS user, I want processes grouped by systemd unit / cgroup with each group foldable to one summed row, so that I can see which service or app is costly instead of a raw tree.

A group row shows unit name, summed CPU %, summed memory and process count; expanding shows child units and processes. A flat sortable list is one toggle away. A search box filters.

**Why this priority**: the second headline feature and the main reason to prefer pulse on NixOS. Grouping accuracy is an explicit acceptance theme.

**Independent Test**: on a fixture cgroup tree the group totals and membership equal the fixture's expected values exactly; on the live machine the unit set and memberships match `systemd-cgls` and unit CPU % within 2 percentage points + 1% of the unit's value of the kernel `cpu.stat` counters read at the same instant (`crates/pulse-core/tests/live_units.rs`); the `systemd-cgtop` cross-check (`scripts/cgtop-compare.sh`, same tolerance) is a manual QA task on a quiet host, because two tools never sample the same window.

**Acceptance Scenarios**:

1. **Given** the process panel in grouped mode, **When** it first shows, **Then** top-level slices (system.slice, user.slice, ...) are collapsed to one row each with summed CPU and memory, sorted by CPU descending.
2. **Given** a collapsed `user@1000.service` group, **When** the user expands it, **Then** its child scopes/services and their processes appear, nested, with their own summed rows; collapsing hides them again and the fold state is remembered across samples.
3. **Given** flat mode, **When** the user sorts by memory then by pid, **Then** the list reorders accordingly and the sort key is visible.
4. **Given** a search term `firefox`, **When** typed, **Then** only processes (and the groups that contain them, shown expanded for the duration of the search) whose name, command line, unit or user match are listed; clearing the search restores the previous fold state.
5. **Given** a process that exits between two samples, **When** the next sample lands, **Then** its row disappears without an error and group totals still add up.

---

### User Story 4 - Kill and renice with confirmation (Priority: P2)

As a desktop user, I want to stop or renice one of my own processes from the list, with a confirmation, so that I can deal with a runaway without leaving pulse, and so that pulse never changes system state silently.

**Why this priority**: valuable but optional; the monitor is complete without it. It is the only part of pulse that changes system state, hence the strict rules.

**Independent Test**: select a user-owned `sleep 600`, send SIGTERM through the dialog: the dialog names pid, command and signal, the process ends, and the result is displayed. Select a root-owned process: no action is offered. Run with `--read-only`: no action UI exists.

**Acceptance Scenarios**:

1. **Given** a selected process owned by the current user, **When** the user opens the action menu and chooses a signal (TERM, KILL, STOP, CONT), **Then** a confirmation shows pid, command, owner and signal, and nothing is sent until the user confirms.
2. **Given** the confirmation, **When** the user cancels (Esc or Cancel), **Then** nothing is sent and no state changes.
3. **Given** a selected process owned by another user (or pid 1, or pulse itself), **When** the user opens its row menu, **Then** action items are disabled with the reason shown, and the core refuses the request even if called programmatically.
4. **Given** the user chooses renice, **When** a value higher (nicer) than the current is confirmed, **Then** it is applied; **When** the value is lower than the current, **Then** pulse refuses with a message and does not try to gain privileges.
5. **Given** the target exited and its pid was reused by another process between selection and confirm, **When** the user confirms, **Then** pulse detects the identity change (start time) and refuses, telling the user.
6. **Given** `--read-only`, **When** the process view is shown, **Then** no action entry points exist.

---

### User Story 5 - Terminal front end with pixel graphs (Priority: P2)

As a user who lives in a terminal, I want `pulse tui` to show the same cards with real anti-aliased pixel charts, so that I get the same calm view without a window.

Text is ordinary terminal text; charts are images placed in the card rectangles using the kitty graphics protocol, or sixel when that is all the terminal supports. A terminal with neither gets a clear message.

**Why this priority**: the user asked for both front ends. It is lower than the window because it builds on the render model proven in the window phase, and carries the protocol risks.

**Independent Test**: run `pulse tui` in kitty (kitty graphics) and in foot (sixel): charts are visibly smooth pixel graphics. In a terminal without either (for example `xterm` without sixel, or a plain Linux console) run the same: a clear message, exit code 3, no chart drawn from characters.

**Acceptance Scenarios**:

1. **Given** kitty (or ghostty, wezterm), **When** `pulse tui` starts, **Then** pulse detects the kitty graphics protocol by query, draws each chart as an image in its card rectangle and text around it, and the palette equals the window's.
2. **Given** foot, **When** `pulse tui` starts, **Then** pulse detects sixel from the device attributes and draws the same charts as sixel images.
3. **Given** a terminal supporting neither protocol, **When** `pulse tui` starts, **Then** pulse prints which protocols it looked for and why none was found (naming SSH/Termius/Linux console as common causes), exits with code 3 and draws nothing from characters.
4. **Given** a supported terminal and `--graphics sixel` on a kitty-capable terminal, **When** started, **Then** sixel is used (the override is honoured).
5. **Given** stdout is not a tty (piped or redirected), **When** `pulse tui` starts, **Then** it emits no escape sequences, prints a one-line message to stderr and exits with code 2.

---

### User Story 6 - Terminal front end: fold, processes, robustness (Priority: P2)

As a terminal user, I want folding, the unit-grouped process view and search to work with the keyboard, and the display to stay correct when I resize the terminal or run inside tmux.

**Why this priority**: without it B would be a picture, not a monitor; it reuses the core and the fold model, so it is mostly mapping.

**Independent Test**: in kitty, expand the CPU card, resize the terminal, switch to the process panel, search, quit; the terminal is left clean. Repeat inside tmux with and without `allow-passthrough`.

**Acceptance Scenarios**:

1. **Given** the overview in B, **When** the user presses the fold key on a card, **Then** it expands (cell-granular, one frame) with the same detail as the window and folds back; the fold state is the same model the window uses.
2. **Given** B running, **When** the terminal is resized (SIGWINCH), **Then** pulse re-queries the cell pixel size, re-lays out, re-renders chart images at the new pixel size and leaves no stale image fragments.
3. **Given** B running inside tmux with `allow-passthrough on` and a kitty-capable outer terminal, **When** it starts, **Then** charts are drawn through passthrough; **Given** passthrough off, **Then** pulse prints the exact setting to enable (`set -g allow-passthrough on`) and exits with code 3 without drawing anything wrong.
4. **Given** B running, **When** the user quits (`q`, Ctrl-C) or pulse panics or receives SIGTERM/SIGHUP, **Then** the terminal is restored: alternate screen left, cursor shown, raw mode off, and chart images deleted.
5. **Given** the process panel in B, **When** the user folds a group, sorts, searches and (if not read-only) renices a process, **Then** behaviour equals the window's, using the same core calls.

---

### User Story 7 - Pulse stays out of the way (Priority: P1)

As a user who leaves a monitor open all day, I want pulse to cost almost nothing while idle and to draw only when something changes or moves, so that watching CPU never costs CPU.

**Why this priority**: constitution principle IV. A monitor that is expensive is wrong; this is verified for both front ends.

**Independent Test**: with all cards collapsed, no input, window visible, run 60 s and read pulse's own CPU ticks: <= 1.0% of one core. Same in `pulse tui` (<= 1.0%). With the window hidden/occluded, the redraw counter does not advance.

**Acceptance Scenarios**:

1. **Given** the window visible and idle, **When** 60 s elapse (idle = all cards folded; with the Processes panel open the cost is 2.16 to 2.18 % in the window and 1.60 to 1.63 % in the terminal front end, an accepted exception for both, ADR-007), **Then** pulse's CPU use is <= 1.0% of one core, and frames are produced only in short bursts after each sample and during animations.
2. **Given** the window occluded or minimised (compositor stops frame callbacks), **When** samples arrive, **Then** no frames are rendered and sampling continues no faster than 1 Hz.
3. **Given** the process panel collapsed or never opened, **When** pulse runs, **Then** the process scanner is not run (cost visible in `strace -c` / ticks); **and Given** it is open at the default interval, **Then** the scanner runs every 2 s, not every second, and the rows stay unchanged between scans.
4. **Given** B idle and no animation, **When** 60 s elapse, **Then** chart images are re-sent only when the chart changed and its redraw is due (every 2 s at the 1 s default, CT-005 1.2), never faster than 30 per second, unchanged charts are not re-sent, and the numbers on the cards still update every second.

---

### User Story 8 - Themes and remembered layout (Priority: P3)

As a user, I want light and dark themes and for pulse to remember which cards were expanded and which groups folded, so that it opens as I left it.

**Why this priority**: polish; the product works without it.

**Independent Test**: toggle theme in both front ends, quit, relaunch: theme and fold state are restored from `$XDG_STATE_HOME/pulse/ui.toml`; with `--no-state` nothing is read or written.

**Acceptance Scenarios**:

1. **Given** the window in dark theme, **When** the user toggles theme, **Then** all cards, charts and text switch to the light palette (same tokens in B) and contrast of body text is at least 4.5:1.
2. **Given** a CPU card expanded and one unit group folded, **When** pulse is restarted, **Then** the same state is restored.
3. **Given** `--no-state`, **When** pulse runs and exits, **Then** no file is created or modified under `$XDG_STATE_HOME/pulse/`.
4. **Given** a corrupt `ui.toml`, **When** pulse starts, **Then** it starts with defaults, tells the user once, and leaves the corrupt file untouched.

---

### Edge Cases

- EC1 Sensor, battery or GPU absent, or a sysfs file unreadable: the card is absent or the field shows "n/a"; no crash, no log spam.
- EC2 Counter wrap or reset (`/proc/stat`, `/proc/net/dev` after interface re-creation): a negative delta is dropped for that sample, the chart keeps the last value, never plots a spike.
- EC3 Process vanishes mid-scan (`ENOENT`/`ESRCH`) or another user's `/proc/<pid>/` entries are partly unreadable: the row is skipped or shows partial data.
- EC4 cgroup v1 or hybrid host, or the `cpu`/`memory` controller not enabled on a cgroup: grouping is unavailable or falls back to summed process figures, with a visible notice; flat mode still works.
- EC5 Very many processes (>= 3000): scan stays within the CPU budget by reusing cached per-pid static data (name, cmdline, cgroup path) keyed by pid + start time.
- EC6 Clock jump or a long pause (suspend/resume): the sample gap is detected; the chart shows a gap, not a smeared line, and rate calculations use measured elapsed time.
- EC7 Interface appears/disappears (USB tether, VPN, docker): the interface list updates; totals are not double counted.
- EC8 Terminal too small for the layout: B shows a one-line "terminal too small (needs WxH)" message and recovers when resized.
- EC9 Display scale factor 1.0 / 1.5 / 2.0 and a monitor refresh other than 60 Hz: charts stay crisp and animation timing is in wall-clock time, not frame counts.
- EC10 pulse started twice, or under a different user: independent instances; nothing shared; actions only for the running user's own processes.
- EC11 A user presses kill rapidly/repeatedly: one confirmation per action; a second request while a dialog is open is ignored.
- EC12 Locale or fonts missing: the window embeds its UI font, B relies on the terminal font; neither crashes.

## Requirements *(mandatory)*

### Functional Requirements

**Core (toolkit-free)**

- **PLS-MON-FR-001 [REQ-019]**: The core crate MUST sample total and per-core CPU, memory (including swap), disk throughput and free space per mounted filesystem, and network rate per interface at about 1 Hz from procfs and sysfs, with no dependency on any GUI, terminal or graphics crate.
- **PLS-MON-FR-002 [REQ-010]**: The core MUST sample temperature (hwmon) and battery (power_supply) when present, and a GPU utilisation counter only when readable without privileges; an absent source MUST yield no card, not an error.
- **PLS-MON-FR-003 [REQ-019, REQ-018, REQ-028]**: The core MUST keep each series in a fixed-capacity history ring buffer (default 300 samples = 5 min at 1 Hz) so memory is bounded regardless of run time.
- **PLS-MON-FR-004 [REQ-018]**: The core MUST sample only what a front end currently shows (visible-set subscription): the process scanner and per-core/per-device detail run only while their panel or detail is visible. While the process panel is open the scanner runs at most every 2 s (every interval when `--interval` is 2 s or more); the other sections keep the chosen interval (CT-001 1.4).
- **PLS-MON-FR-005 [REQ-019, REQ-020]**: The core MUST expose one immutable snapshot per sample plus history access to both front ends, and MUST let a front end obtain new snapshots without busy-polling: either a synchronous `sample()` the front end calls on its own 1 Hz deadline, or a background sampler that calls a wake callback when a snapshot is ready.
- **PLS-MON-FR-006 [REQ-014, REQ-029]**: The core MUST build the cgroup v2 unit tree from `/proc/<pid>/cgroup` and `/sys/fs/cgroup`, and report per group the process count, CPU % (from `cpu.stat` usage deltas) and memory (`memory.current`), falling back to summed process figures when a controller is off.
- **PLS-MON-FR-007 [REQ-015]**: The core MUST provide a flat process list with sort by CPU, memory, pid, name and user, and a filter by name, command line, unit, user and pid.
- **PLS-MON-FR-008 [REQ-020]**: The core MUST hold the fold/collapse state model (which cards are expanded, which groups are folded, sort key, filter text, theme) as plain data with get/set/toggle operations that both front ends use, and the palette tokens for the light and dark themes, which the render model consumes.

**Render model (shared)**

- **PLS-MON-FR-009 [REQ-002, REQ-007, REQ-008]**: A toolkit-free render-model crate MUST define the card list, the card layout rules, the chart geometry (history + interpolation phase + size -> smoothed area outline and fill polygon), so that both front ends draw from the same data.
- **PLS-MON-FR-010 [REQ-011, REQ-001]**: The default look MUST have no grid lines and no axis tick clutter, use a restrained palette from the theme tokens, and offer light and dark themes.
- **PLS-MON-FR-011 [REQ-017]**: Chart geometry MUST support interpolation between the last two samples with a phase parameter, so a front end can animate between 1 Hz samples without new data; scale limits (for rate charts) MUST ease rather than jump.
- **PLS-MON-FR-012 [REQ-008]**: A parity check MUST fail the build when the two front ends' card list, fold behaviour or palette tokens diverge from the render model (both consume the model; there is no second definition).

**Window front end (A)**

- **PLS-MON-FR-013 [REQ-003, REQ-010]**: A MUST show CPU, memory, disk and network cards (and temperature, battery when present) each with a current value and an anti-aliased area chart drawn on the GPU.
- **PLS-MON-FR-014 [REQ-012]**: A MUST expand and collapse a card by click and by keyboard (focus, arrow keys, Enter/Space), with visible focus.
- **PLS-MON-FR-015 [REQ-013, REQ-027]**: A MUST animate expand/collapse (about 300 ms, eased, time-based) and MUST hold the display frame rate during it.
- **PLS-MON-FR-016 [REQ-017, REQ-018, REQ-026]**: A MUST repaint only when a new snapshot arrives, an animation runs, or input occurs; it MUST NOT run a continuous redraw loop and MUST NOT render while occluded. "Idle" in this feature means every card folded; the open Processes panel is a stated exception to the 1.0 % limit in both front ends (ADR-007).
- **PLS-MON-FR-017 [REQ-021]**: A MUST run natively on Wayland (Hyprland) first and fall back to X11 through the toolkit.

**Process view and actions (both front ends via the core)**

- **PLS-MON-FR-018 [REQ-014]**: The process panel MUST show the unit/cgroup tree with each group collapsible to one row of summed CPU, memory and process count, expanding to child groups and processes, with the fold state kept across samples.
- **PLS-MON-FR-019 [REQ-015]**: The process panel MUST offer a flat sortable mode and a search/filter box; during a search, groups containing matches appear expanded without altering the remembered fold state.
- **PLS-MON-FR-020 [REQ-016, REQ-023]**: Process actions MUST be limited to the signals TERM, KILL, STOP, CONT and to renice toward a higher (nicer) value, on processes owned by the current user, excluding pid 1 and pulse itself.
- **PLS-MON-FR-021 [REQ-016]**: Every action MUST require an explicit confirmation naming pid, command, owner and the action, and MUST show its result; nothing is ever sent without a confirmation.
- **PLS-MON-FR-022 [REQ-016, REQ-023]**: Before applying a confirmed action the core MUST verify the target's identity (pid and start time), and use a pidfd for signals, and MUST refuse with a message if the identity changed or the target is not owned by the user; the core enforces this regardless of front end.
- **PLS-MON-FR-023 [REQ-023]**: With `--read-only` no action entry point MUST exist in either front end.

**Terminal front end (B)**

- **PLS-MON-FR-024 [REQ-004]**: B MUST detect terminal image support at startup by querying the terminal (kitty graphics query, device attributes for sixel) and prefer kitty graphics, then sixel; `--graphics kitty|sixel` overrides detection.
- **PLS-MON-FR-025 [REQ-006]**: When neither protocol is available B MUST print a message naming the protocols tried and common causes, exit with code 3, and MUST NOT draw graphs from characters.
- **PLS-MON-FR-026 [REQ-005, REQ-007]**: B MUST render text (labels, numbers, process rows) as ordinary terminal text and each chart as a pixel image rendered from the shared chart geometry with anti-aliasing and the shared palette.
- **PLS-MON-FR-027 [REQ-017, REQ-031]**: B MUST re-send an image only when its content changed, at most 30 times per second overall, and each chart image at most every `ceil(2 s / interval)`-th sample (every 2 s at the default 1 s interval; the first draw, a resize, a theme change and a fold change redraw at once; text and numbers still update every sample, CT-005 1.2, ADR-008), and MUST replace images in place (kitty image ids / sixel re-placement) without flicker.
- **PLS-MON-FR-028 [REQ-032]**: B MUST handle terminal resize (re-query cell pixel size, re-layout, re-render, clear stale images) and a too-small terminal (message, recover on resize).
- **PLS-MON-FR-029 [REQ-032]**: When stdout is not a tty B MUST emit no escape sequences, print one line to stderr, and exit with code 2.
- **PLS-MON-FR-030 [REQ-032]**: Inside tmux B MUST either wrap graphics for passthrough (when `allow-passthrough` is on and the outer terminal supports it) or print the exact fix and exit with code 3; it MUST NOT emit images tmux will drop or print as garbage.
- **PLS-MON-FR-031 [REQ-033]**: Over a terminal that cannot show images (SSH from a phone, Termius, Linux console) B MUST say so in the FR-025 message instead of printing garbage or timing out silently (the detection query has a bounded timeout of 500 ms).
- **PLS-MON-FR-032 [REQ-012, REQ-013]**: B MUST support the same fold model and keyboard operations as A (cell-granular, no animation), including process grouping, sort, search and actions.
- **PLS-MON-FR-033 [REQ-032]**: B MUST restore the terminal on every exit path (normal quit, panic, SIGINT, SIGTERM, SIGHUP): leave the alternate screen, show the cursor, disable raw mode and mouse reporting, delete its images.

**Packaging, platform, privacy, state**

- **PLS-MON-FR-034 [REQ-009, REQ-024]**: pulse MUST be built as one binary `pulse` (window by default, `pulse tui` for the terminal) with Cargo features `gui` and `tui` so a terminal-only build excludes the GPU stack.
- **PLS-MON-FR-035 [REQ-021, REQ-022]**: The repository MUST provide a Nix flake with a dev shell and a package whose binary finds vulkan, wayland and xkbcommon at runtime on NixOS without manual environment setup.
- **PLS-MON-FR-036 [REQ-023]**: pulse MUST NOT create network sockets (AF_INET/AF_INET6), contain telemetry, or write any file other than its own state file.
- **PLS-MON-FR-037 [REQ-011, REQ-012]**: pulse MUST persist theme, expanded cards, folded groups and sort key in `$XDG_STATE_HOME/pulse/ui.toml` and restore them; `--no-state` disables reading and writing; a corrupt file is ignored and left untouched.
- **PLS-MON-FR-038 [REQ-030]**: The project MUST include a headless render check that renders the overview from a fixture snapshot to a PNG without a display (the shared tiny-skia path for B; an offscreen wgpu path for A) and compares it with a stored reference within a stated tolerance.
- **PLS-MON-FR-039 [REQ-025]**: v1 MUST NOT include remote monitoring, plugin loading, Windows or macOS support, a web UI, an alert/notification system, or character-drawn graphs; the dependency tree MUST contain no HTTP/web-server crate.

### Key Entities

- **Sample / Snapshot**: one immutable reading of CPU (total, per core, frequency), memory, swap, disks, filesystems, interfaces, sensors, and optionally the process list at a timestamp.
- **Series / History**: a fixed-capacity ring buffer of timestamped values for one metric.
- **UnitNode**: a cgroup v2 node (slice/scope/service) with children, process ids, CPU %, memory, name.
- **ProcessEntry**: pid, start time, name, command line, owner uid, state, CPU %, RSS, nice, unit path.
- **FoldState**: expanded cards, folded unit paths, sort key, filter text, theme; plain data.
- **Theme / Palette tokens**: named colours for light and dark, one set shared by A and B.
- **ChartGeometry**: for one series, size and phase: the smoothed outline polyline and the fill polygon; toolkit-free.
- **ActionRequest / PendingAction**: a proposed signal or renice bound to a target identity (pid + start time), valid only after confirmation.
- **TerminalCaps**: detected graphics protocol, cell pixel size, tmux/passthrough state.

## Non-Functional Requirements

| Category | Requirement | Priority |
|---|---|---|
| Performance | Idle CPU of pulse <= 1.0% of one core for A and for B (60 s, visible, no input, cards collapsed). One sample cycle without the process scan <= 1 ms CPU, with the scan <= 20 ms for about 400 processes, scaled linearly for more (CPU time of the sampling thread); the scan runs at most every 2 s while the panel is open (CT-001 1.4). The 1.0 % limit is for the folded state; with the panel open it is 2.16 to 2.18 % (A) and 1.60 to 1.63 % (B) on this host, accepted for both (ADR-007). A expand/collapse holds the display frame rate (p99 frame time <= 1.25 x refresh interval). B emits <= 30 image updates/s. | P1 |
| Scalability | Handle 3000 processes and 128 logical cores within the same budgets by caching static per-pid data; history memory bounded by ring capacity. | P2 |
| Security | Read-only by default for system state; reads only `/proc`, `/sys` and `/etc/passwd` (uid to user name, once); actions only after confirmation, own processes only, pidfd-based; no network sockets; no `unsafe` outside a reviewed minimal set; no privilege escalation (no sudo/polkit); window and terminal input is never passed to a shell. | P1 |
| Reliability | Missing sensors/permissions degrade to absent cards; counter wraps do not spike; the terminal is always restored; sample gaps shown as gaps. | P1 |
| Maintainability | Core and render model have no toolkit dependency (checked by `cargo tree` in CI); each source file <= 200 lines; one definition of cards, fold state and palette; core tested on fixture `/proc` snapshots. | P1 |
| Data integrity | History values and group totals are derived from kernel counters via deltas over measured elapsed time; group membership sums equal member sums (property test). | P1 |
| Observability | `--debug` writes a diagnostic summary (sample duration, frames, detected protocol, cgroup version) to stderr only; no telemetry, no log files. | P2 |
| Resource use | Resident memory: A <= 150 MB, B <= 40 MB after 10 minutes with the process panel open (targets; measured and recorded in the first spike). | P2 |
| Accessibility | Keyboard-only operation in both front ends; body text contrast >= 4.5:1 in both themes; focus always visible; a reduced-motion option disables animation. | P2 |
| Compatibility | Linux kernel with cgroup v2 and procfs; NixOS + Hyprland first; X11 fallback for A; B on kitty, ghostty, wezterm (kitty graphics) and foot (sixel). | P1 |

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **PLS-MON-SC-001**: Window front end idle CPU <= 1.0% of one core over 60 s (visible, no input, all cards collapsed), measured from `/proc/<pid>/stat` utime+stime deltas, on the user's machine. Folded is 0.40 to 0.53 % (Phase 11, two runs; 0.40 to 0.47 % in Phases 7 and 8). The open Processes panel is outside this criterion, in both front ends (ADR-007).
- **PLS-MON-SC-002**: Terminal front end idle CPU <= 1.0% of one core over 60 s in kitty and in foot, same method. Same definition: all cards folded. The open Processes panel is outside this criterion for B too: 1.60 to 1.63 % measured (ADR-007).
- **PLS-MON-SC-003**: Window expand/collapse: p99 frame time <= 1.25 x the display frame interval during a 300 ms transition and at most 1 dropped frame in 20 consecutive toggles (60 fps on a 60 Hz display), measured with the front end's frame-time counter.
- **PLS-MON-SC-004**: History correctness: CPU % within 1 percentage point, memory and disk bytes within 1%, network rate within 5% of an independent `/proc` read over the same interval, over a 60 s scripted load (fixture test exact; live test within tolerance).
- **PLS-MON-SC-005**: cgroup grouping: on the fixture tree the group set, membership and totals match expected exactly; live, the set of units and pid membership equals `systemd-cgls` output when the system is quiescent and unit CPU % within 2 percentage points + 1% of the unit's value of the kernel `cpu.stat` counters read at the same instant (`crates/pulse-core/tests/live_units.rs`); the `systemd-cgtop` cross-check (`scripts/cgtop-compare.sh`, same tolerance) is a manual QA task on a quiet host, because two tools never sample the same window.
- **PLS-MON-SC-006**: Visual check: the headless overview render (dark and light) differs from the stored reference by <= 0.5% of pixels beyond a per-channel threshold of 8; a real-session screenshot of the window and of B in kitty are captured and reviewed by the user.
- **PLS-MON-SC-007**: B is correct in kitty (kitty graphics) and in foot (sixel): charts are pixel images (verified by capturing the escape stream and confirming image payloads and the absence of block/braille glyphs in chart areas); resize leaves no stale image; non-tty exits 2; no-protocol exits 3; tmux passthrough on works or off prints the fix.
- **PLS-MON-SC-008**: Privacy: `strace -f -e trace=network` over a 60 s run shows no AF_INET/AF_INET6 socket creation; the only file written is `ui.toml` (checked with `strace -e trace=openat,creat` filtering write modes).
- **PLS-MON-SC-009**: Parity: a test enumerates the card list, fold operations and palette tokens consumed by A and B and fails if either defines its own.
- **PLS-MON-SC-010**: Start-up: first frame within 500 ms of launch (A) and first image within 300 ms (B) on this machine, after detection.
- **PLS-MON-SC-011**: Action safety: for a user-owned target the action works after confirmation; for another user's process, pid 1, pulse itself, a changed identity, a lower nice value and `--read-only` the action is refused, each covered by a test.

## Assumptions

- Target machine: this laptop (Intel iGPU, coretemp, nvme, BAT0, wifi, NixOS, Hyprland); numbers in SC-001..003 and SC-010 are measured here. [From host inspection.]
- v1 Linux only; cgroup v2 unified hierarchy (NixOS default); on v1/hybrid hosts grouping is unavailable and flat mode is used (EC4).
- Sampling interval 1 s default, adjustable with `--interval` (0.5 to 5 s); the history window is 5 minutes by default. The process scan is slower than the sampling while the panel is open: once per `ceil(2 s / interval)` cycles, so every 2 s at the default (CT-001 1.4, ADR-006); between scans the panel shows the last scan's rows.
- Defaults chosen where the brief was silent (see `clarifications.md`, all adopted): idle definition (B-1), tolerances (B-2, B-3, B-4), actions on with confirmation and `--read-only` (C-1), state file (C-2), B has no animation (C-3), no group-level actions (C-4), `/proc/net/dev` for network (C-5), cgroup files for group totals (C-6), message-and-exit when no graphics (D-3), GPU card only when readable (E-1).
- The core's per-process CPU % is relative to one core (htop convention); group CPU % likewise, so it can exceed 100% and is shown unclamped (`format::cpu_share`, CT-002 1.3); total CPU is 0-100% of all cores.
- Affected surfaces: greenfield repository; nothing to migrate.
- The terminal image protocols are used only for charts; text, selection and keyboard handling stay with the terminal.
- Non-goals (carried from the brief, REQ-025): remote monitoring, plugins, Windows and macOS, a web UI, an alert/notification system, character-drawn graphs in B. A web or other front end later would reuse the core and render model but is not built.
- Dependencies assumed available: a GPU with Vulkan (or lavapipe for headless tests), the Wayland compositor's protocols, a terminal with kitty graphics or sixel for B.
