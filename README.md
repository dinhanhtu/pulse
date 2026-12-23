# pulse

A system monitor that stays quiet. One window (`pulse`) or one terminal screen (`pulse tui`) shows
CPU, memory, disk, network, temperature and battery as six cards with history charts, and a
Processes panel that groups processes by systemd unit. Cards fold; the Processes panel can signal
and renice your own processes after a confirmation that names the pid, the command, the owner and
the action.

Linux only. Both front ends read `/proc`, `/sys` and the cgroup tree through one shared core
(`pulse-core`, `pulse-scene`); neither toolkit crate is a dependency of that core (checked with
`cargo tree`).

This file states what was measured or run. Anything that was not is listed under
[Not verified](#not-verified).

## Install and run

```
nix run path:.            # the window (needs a Wayland or X11 display)
nix run path:.#pulse-tui  # terminal-only build, no window libraries
pulse                     # window
pulse tui                 # terminal, pixel charts
```

Inside the dev shell: `nix develop`, then `cargo build --release -p pulse`.

| Flag | Meaning |
|---|---|
| `--theme dark\|light` | colour theme; the saved one when omitted, else dark |
| `--interval <secs>` | seconds between samples, 0.5 to 5, default 1 |
| `--read-only` | remove every action entry point: no signals, no renice |
| `--no-state` | neither read nor write `ui.toml` |
| `--reduce-motion` | expand and collapse instantly in the window |
| `--debug` | diagnostics on stderr, see [Debug output](#debug-output) |
| `tui --graphics kitty\|sixel` | skip detection and use this protocol |
| `status [--json] [--no-why] [--samples N]` | one-shot read-only snapshot and `Why slow?` findings (no UI, no saved state, works in pipes) |

Exit codes of the command line: 0 ok, 1 internal error, 2 `tui` without a terminal, 3 `tui` with
no usable graphics protocol, 4 no window could be opened, 64 usage error. `pulse explain` adds 5 to 9,
see [Explain](#explain-optional-and-off-in-the-default-build).

Saved state is one file, `$XDG_STATE_HOME/pulse/ui.toml` (default `~/.local/state/pulse/ui.toml`):
theme, which cards are open, folded process groups, flat or grouped, sort. It is written atomically
(a temporary file next to it, then a rename). Two instances with separate state directories were run together and each kept its own choices;
two instances sharing one state directory were not tried.

### Install from the binary cache

CI builds the packages and pushes them to the public Cachix cache `dinhanhtu`, so installing needs no local
compile (x86_64-linux). The cache is public-read; nothing needs a token to use it.

```
cachix use dinhanhtu                  # adds the cache to your nix configuration
nix run github:dinhanhtu/pulse        # the window
nix run github:dinhanhtu/pulse#pulse-explain   # the build with `pulse explain`
```

Without the `cachix` tool, add these two lines to `/etc/nix/nix.conf` (or `~/.config/nix/nix.conf` if you are a
trusted user):

```
extra-substituters = https://dinhanhtu.cachix.org
extra-trusted-public-keys = dinhanhtu.cachix.org-1:ghch7yv8zHfnwpn7/MkynPSm4wSI8RHjKH33PQCWZHI=
```

The packages are built with the test phase off; the workflow runs fmt, clippy and the test suite from the dev
shell instead.

Maintainers: `.github/workflows/nix.yml` builds `.#pulse` and `.#pulse-explain` on pushes to `main` and on
manual runs, and pushes them only when the repository secret `CACHIX_AUTH_TOKEN` is set (GitHub > Settings >
Secrets and variables > Actions). A push that Cachix refuses fails the build job. Pull requests build without
pushing and without secrets.

## Download a release

Each version tag (`v*`) gets a page on [Releases](https://github.com/dinhanhtu/pulse/releases) with one
archive per CPU: `pulse-<tag>-x86_64-linux.tar.gz` and `pulse-<tag>-aarch64-linux.tar.gz`, plus `SHA256SUMS`.
They are plain `cargo build --release` builds of the default features (window and terminal, no `explain`) made
on Ubuntu 22.04, so they need glibc 2.35 or newer. Linux is the only supported system; macOS and Windows are not.

```
sha256sum -c --ignore-missing SHA256SUMS     # run next to the downloaded archive
tar -xzf pulse-<tag>-x86_64-linux.tar.gz
./pulse-<tag>-x86_64-linux/pulse             # window; `pulse tui` for the terminal
```

The window needs a Vulkan driver and Wayland or X11 (with libxkbcommon), which it loads at run time. `pulse tui`
needs none of them, only a terminal with kitty or sixel graphics. `nix run github:dinhanhtu/pulse` is the other
route. `SHA256SUMS` is the only integrity check the releases carry; there are no signatures.

Maintainers: `.github/workflows/release.yml` builds and publishes on a pushed `v*` tag. A tag with a hyphen
(`v0.1.0-rc1`) is marked as a pre-release. The tag must match the crate version in `Cargo.toml` (`v0.1.0` or
`v0.1.0-rc1` for 0.1.0); the workflow fails before building otherwise. A manual run builds the archives as
workflow artifacts and creates no release.

## Why slow?

The seventh card, **Why slow?**, spans the full width directly above **Processes** and is folded by default. Folded it costs nothing: the sampler reads none of
its files and sends no diagnosis. Open it and pulse reads pressure-stall files (also per cgroup),
`vmstat`, interrupt and softirq counters, cpufreq and thermal throttle counters, block-queue files and GPU
files, then names the resource that is limiting the machine and says why, in one wording shared by the
window and the terminal (`crates/pulse-scene/src/why/`). A finding needs several consecutive samples
before it appears and several calm ones before it clears, so it does not flicker; a clear takes up to 20 s at
a 5 s interval. The card shows a headline and the first three findings with the unit or process that
causes most of it; `pulse explain` lists all of them.

Per-CPU interrupt rows (`LOC`, `RES`, `CAL`, `TLB`), total IRQs, and `TIMER` softirq scale by the logical CPU count from `/proc/interrupts` so healthy multi-core hosts do not false-alarm. The remaining thresholds are defaults chosen without real incidents `[INFERENCE]`; they are one table in
`crates/pulse-core/src/diag/rules/table.rs` and are meant to be tuned by someone who has watched the card on a slow
machine. Whether the wording and thresholds are right on a real desktop under real load was **not**
judged (QA-015 is open for the user). See ADR-009 and ADR-011.

## One-shot status (`pulse status`)

`pulse status` samples synchronously with no window, no terminal checks, and no `ui.toml` reads or writes. It prints calm plain text (picking the busiest non-loopback `up` interface, CPU average clock when exposed, battery health/cycles, GPU VRAM/clocks on `amdgpu`, and `Why slow?` findings) or deterministic JSON with `--json` (`schema_version: 1`, `null` for absent sensors and non-finite floats). By default it takes `process_every() + 1` samples (3 at 1 s) so `why_slow.ready` is `true` on the first run; pass `--no-why` (defaults to 1 sample) to skip diagnostic reads, or `--samples N` (`1..=10`) to override.

## The terminal front end needs a graphics protocol

`pulse tui` draws the charts as real pixels, not block or braille glyphs. It needs a terminal that
speaks the kitty graphics protocol or sixel. It asks the terminal first and waits 500 ms for an
answer. If nothing answers it prints a four-line message and exits with code 3; it does not draw
degraded charts.

| Terminal | Result in this project |
|---|---|
| kitty | works, kitty protocol, detected |
| ghostty 1.4.0 | works, kitty protocol, detected; see the cursor note below |
| foot 1.28.0 | works, sixel, detected (DA1 attribute 4) |
| tmux 3.8 inside kitty or foot | works only with `set -g allow-passthrough on`; with it off pulse says so and exits 3 |
| Termius, plain SSH sessions to terminals without graphics | not available: the protocols are not forwarded. Not tested on Termius itself |

All of these were run under a private headless `cage` compositor, never on the desktop session
(`scripts/term-matrix.md`, evidence in `specs/001-pulse/evidence/`).

Notes from those runs:

- **sixel** is composited over the card colour, so the terminal background must match the card
  colour; the foot screenshot (screenshot removed from the public repo: it showed a real session) showed no visible box.
- **tmux**: the cursor move for an image has to travel inside the last passthrough string, otherwise
  tmux puts its cursor back and the image lands in the wrong cell. That is handled. tmux window
  switching with an image on screen was not tried.
- **ghostty**: a hollow cursor box can stay beside the old prompt when `pulse tui` is started from a
  shell. It is ghostty's unfocused-window cursor; once ghostty has drawn a visible cursor, a later
  hide does not remove it. Pulse's own contribution (showing the cursor on every layout change)
  was fixed. The cage window never has focus, so a focused ghostty was not checked.
- **`NO_COLOR`** is honoured by the terminal library: with it set the text colours and card
  backgrounds vanish while the charts stay coloured.
- Resize was exercised in kitty, ghostty and foot (900x560, a too-small size, back); below 40x15
  cells pulse shows a message instead of cards.

## Keys

Both front ends use the same map (`crates/pulse-scene/src/keys.rs`).

| Key | Action |
|---|---|
| `Tab`, `Down`, `j` / `Shift-Tab`, `Up`, `k` | next / previous card; in the open Processes panel `Down`/`Up`/`j`/`k` move over the rows, process groups included, and pick the process under them |
| `Enter`, `Space`, `Right`/`l`, `Left`/`h` | toggle / open / close the focused card (on a process group row: that group; on a process row `Enter` and `Space` do nothing and `Left` leaves the panel) |
| `/` | filter processes; `Enter` accepts, `Esc` cancels |
| `f` | flat or grouped process list |
| `c` `m` `p` `n` `u` | sort by cpu, memory, pid, name, user |
| `x` `X` `z` `Z` | TERM, KILL, STOP, CONT on the picked process (confirmation first; `Cancel` is the default button) |
| `r` | renice the picked process (only upwards, a higher nice value) |
| `t` | switch dark and light |
| `q`, `Ctrl-C` | quit |

Actions refuse: another user's process, pid 1, pulse itself, a process whose identity changed
since it was picked, a lower nice value, and everything under `--read-only`. Each refusal is
covered by a test.

**Window keyboard notes.** Process group rows (the unit rows) fold from the keyboard with the same
keys and the same code as the terminal front end. While a search is typed the groups are open and
the fold keys leave them alone. After using the search box, `Tab` moves the egui widget focus to the toolbar buttons and `Return`
presses the focused button (for example Flat) instead of folding a card.

Keyboard-only runs of both front ends (fold, filter, pick, renice, terminate, theme, quit, restart
with the same saved state) are in `specs/001-pulse/evidence/phase12/walk-*` (the screenshots of those runs were removed from the public repo: they showed a real session). Contrast of every
palette token on every surface, both themes, is checked by `scripts/contrast-table.sh` and by unit
tests: body text at least 4.5:1, chart lines and the focus ring at least 3:1.

## Measured results

From `specs/001-pulse/measurements.md`. Method: the process's own `utime+stime` from `/proc/<pid>/stat`
over 60 s, headless cage at 1280x720. The development host was busy (load 4 to 16, CPU pressure 2
to 4 %), so these are not quiet-machine figures; each row there carries its load and pressure.

| What | Result | Limit |
|---|---|---|
| window, all cards folded | 0.40 and 0.53 % of one core | 1.0 % |
| `pulse tui`, all cards folded | 0.77 and 0.88 % | 1.0 % |
| `pulse tui`, Processes panel open | 1.60 and 1.63 % | none (accepted exception, below) |
| window, Processes panel open | 2.13 to 2.18 % | none (accepted exception, below) |
| `pulse tui` image placements | 3 per second (one per card every 2 s) | 30 |

**Accepted exceptions (ADR-007).** The 1.0 % limit is defined as "all cards folded". With the
Processes panel open both front ends exceed it, because the panel rescans every process every
2 s. The window's cost is a per-frame repaint plus the scan; the terminal front end's is the scan
and the text redraw. The cause of the terminal front end's smaller extra is [INFERENCE]; it was
not isolated. The user accepted the exception for both front ends on 2026-12-22.

**Frame time of the window while a card toggles** (20 toggles, release, cage, no real vsync): p50
16.05 ms (one 60 Hz frame), p99 20.4 to 24.4 ms, 16 to 17 frames over 17.2 ms out of 552. The
target of p99 at most 16.7 ms (SC-003) was **not met** in this environment, and the real display
was not measured. The cost of the window's own frame work was p50 0.21 ms, p99 4.2 ms, so the
misses follow scheduler contention. `scripts/frame-time.sh` fails when p99 exceeds 20.8 ms or
more than one frame drops.

Other checks that ran: history against an independent `/proc` read, unit tree against
`systemd-cgls` and `systemd-cgtop`, the headless render of the overview against a stored
reference in both themes, and a parity test that fails if either front end defines its own card
list, fold operations or palette. See `specs/001-pulse/measurements.md` and
`specs/001-pulse/tc-coverage.md`.

## Explain (optional, and off in the default build)

`pulse explain` observes the machine for a few seconds, prints the findings, and can ask one local model
program to put them into plain words. It is **not in the default build**; there `pulse explain` is a usage
error (exit 64) that says how to enable it:

```
cargo build --release --features explain       # or: nix build .#pulse-explain
pulse explain --print-config-example           # prints a starting explain.toml, writes nothing
```

Nothing is downloaded and nothing leaves the computer. You install the runtime and the model yourself and
write `$XDG_CONFIG_HOME/pulse/explain.toml` (default `~/.config/pulse/explain.toml`); there is no default
runtime and none is detected. Without a config the command exits 5 and says so.

| `kind` | what runs | notes |
|---|---|---|
| `llama-cli` | `command` (default `llama-cli`) with `-m model -p prompt -t threads -c ctx -n max_tokens -ngl gpu_layers --no-display-prompt --no-conversation --offline --log-disable` | the primary. `--no-conversation` is rejected by the `llama-cli` of llama.cpp 1.0.0 that was tried, whose one-shot program is `llama-completion`: set `command = "llama-completion"` there (the printed example does). Other builds were not tried `[INFERENCE]` |
| `ollama` | `ollama run MODEL PROMPT --keepalive 0 --nowordwrap` | secondary and only when named; weaker: the model lives in the ollama daemon, outside the memory cap below |
| `custom` | your `command` and `args`, with `{model} {threads} {ctx} {max_tokens} {prompt}` replaced | one argv element per placeholder, never through a shell |

**What the prompt contains.** Fixed instruction text plus words and numbers from a closed list: finding kind,
severity, a few figures such as how long tasks waited, and coarse classes ("a system service", "a user
program"). No process name, command line, user, unit name, path, hostname, device name or free text can
enter, by construction (`crates/pulse-explain/src/input.rs`) and by a test that feeds hostile strings through
1200 generated cases and checks that the prompt is unchanged and uses only words from the template
(`crates/pulse-explain/tests/ct007.rs`). It is at most 2048 bytes ASCII; findings that do not fit are dropped, most
important kept first. On a terminal the exact prompt is printed to stderr first and you answer
`Run it? [y/N]` (default no). With `--yes`, or when stdin or stderr is not a terminal, it runs without asking.
`--show-prompt` prints it first, `--dry-run` prints it and nothing else and runs nothing (no config needed).

**Limits.** Findings are printed before the model runs; if the model fails they are kept.

| What | Value |
|---|---|
| time limit | `limits.timeout_secs`, default 120, 5 to 600; the runtime is killed and reaped (exit 8) |
| soft memory cap | `limits.memory_mib`, default 4096, at least 256; the child's own resident size is read every 200 ms and it is killed over the cap (exit 7), so it can overshoot between two reads; a model file larger than 80 % of the cap is refused before anything starts (exit 6) |
| hard memory cap | `runtime.hard_cap = "auto"` (default `"off"`) starts the runtime in a `systemd-run --user --scope` with `MemoryMax` and no swap; where that does not work, pulse says so in one line on stderr and uses the soft cap only |
| output | stdout read up to 64 KiB, stderr 8 KiB, the text shown at most 4 KiB with control characters removed, always after the line "Generated by a local model." |
| priority | the runtime runs at nice 10 |

Exit codes: 0 done (also a "no" answer), 5 no runtime configured or found, 6 no model or a model over the
cap, 7 the runtime failed (its status and the last stderr lines are shown), 8 timeout, 9 empty output, 64
usage or bad config. The wording is generated by a model and **no claim is made about its accuracy**; one real
smoke run is recorded in `specs/002-why-slow/measurements.md`.

**Known limits.** Ctrl-C reaches pulse and the runtime together (same process group) and both end. A
`SIGTERM` or `SIGKILL` sent to pulse alone, or a runtime that moves itself to another process group, can leave the
runtime running. The soft cap does not see the memory of an ollama daemon. A runtime that forks can
leave a grandchild.

## Privacy

Pulse opens no internet socket, sends no telemetry, and writes no file other than `ui.toml`.
Checked by `scripts/privacy-strace.sh <window|tui|explain>`: `strace -f -y` of pulse alone for 60 s
(with the Processes panel and the Why card open; `explain` is one run against a fake runtime, where the
config must be opened read-only and nothing may be written),
then a check that every socket is `AF_UNIX`, that nothing is read outside
`scripts/privacy-allow.txt`, and that the only write-open is `ui.toml` or its temporary file (plus
device nodes). The window run had 5 `AF_UNIX` sockets and the terminal run 2, no `AF_INET`. The
script was shown to fail when fed an injected internet connection, an injected read and an
injected write (`evidence/phase12/qa018-inject-*.txt`).

**Opening the Why card was traced too.** The first card-open traces failed on reads the allow list did not
have: driver names and versions (`/proc/modules`, `/sys/module/*/version`, read once on open), and the
kernel counters of the card. They are read-only and name no process; they were added to
`scripts/privacy-allow.txt`, and both traces then passed (window `AF_UNIX`=5, terminal 2, no `AF_INET`).

**The check found a real violation.** The first window run failed: the GPU driver (Mesa) wrote
`~/.cache/mesa_shader_cache/index` and read about twenty cache files through pulse's own
process. Fix: the window re-executes itself once with `MESA_SHADER_CACHE_DISABLE=true`,
`MESA_GLSL_CACHE_DISABLE=true` and `__GL_SHADER_DISK_CACHE=0` set (`crates/pulse/src/driver_cache.rs`). Costs and limits of that:

- shaders are recompiled at every start (the start-up time was not measured, see below);
- a user's own `=false` value for those variables is overridden;
- the NVIDIA cache is covered only by the environment variable and **was not verified** (the test
  host uses Mesa);
- the terminal front end is not affected, it loads no driver.

## Debug output

`--debug` writes lines to stderr, one per event, in the form
`pulse: debug <event> key=value ...`. A value with whitespace, a quote, a backslash or an empty
value is quoted. Nothing else goes to stderr in debug mode except fatal errors.

| Event | Fields | When |
|---|---|---|
| `backend` | `name=wayland\|x11` | window start |
| `frames` | `drawn= measured= p50_ms= p99_ms= max_ms= dropped=` | window exit |
| `detect` | `result=ok protocol= source=forced\|probed cell_px=WxH tmux= passthrough=` | `tui` start |
| `detect` | `result=refused reason=timeout\|tmux-no-passthrough\|not-a-tty` | `tui` refusal |
| `frames` | `placed= secs=` | `tui` exit |
| `state` | `notice="..."` | the saved state could not be used; the text says why and the defaults are used |
| `save-failed` | `error=...` | the state file could not be written |

Example, window under a Wayland compositor:

```
pulse: debug backend name=wayland
pulse: debug frames drawn=21 measured=12 p50_ms=1.6 p99_ms=24.6 max_ms=24.6 dropped=1
```

That example is start-up frames on a loaded host, not a frame-time measurement.
The format lives in `crates/pulse-core/src/debug/` and is covered by unit tests and by pty tests of
the real binary; it is not part of the frozen CLI contract.

## Display and fonts

The window was run at display scale 1.0, 1.5 and 2.0 on a Wayland compositor (a real compositor
scale) and on X11 through Xwayland (`WINIT_X11_SCALE_FACTOR`), and with the host fonts hidden. At 1.5 the layout has two columns and at 2.0
one column (the rest scrolls); with the host fonts hidden the layout and typeface are the same. Screenshots: removed from the public repo (they showed a real session); the run logs are `specs/001-pulse/evidence/phase12/display-*.txt`.

**Font note.** The window looks nothing up on the host: it uses the font embedded in egui (Ubuntu-Light) plus Hack as a glyph fallback for the arrows and the degree sign, so a host without fonts draws the same text (the no-font run hides the host font configuration and the frame is the same layout). The terminal front end uses the terminal's own font.

Refresh rate is covered by a unit test (the value drawn at each frame follows the curve of its
own time at 30, 60, 144 and 240 Hz). The headless compositor cannot change its refresh rate, so
no real display at another rate was run.

## Not verified

- A real session: screenshots of the window and of `pulse tui` in kitty on the actual desktop
  (QA-019) were not taken; nothing here ran on it. SC-006's real-session half is open.
- Frame time at 16.7 ms p99 on a real 60 Hz display (SC-003): not met under the headless compositor.
- Start-up time: first frame within 500 ms (window) and first image within 300 ms (terminal), SC-010.
  Not measured.
- SSH, Termius, tmux window switching with an image on screen, a focused ghostty, a Linux console.
- The NVIDIA shader cache switch, real-hardware display scale, real multi-monitor setups,
  real refresh rates other than 60 Hz.
- Idle CPU on a quiet machine; the host was busy for every measurement.
- The Why card in a real session under a real slow-down (QA-015), and the choice of its thresholds.
- `pulse explain` with a model other than the one smoke run (ollama, `qwen2.5-coder:3b`, CPU), and any
  `llama.cpp` build but 1.0.0; CPU against Vulkan was not compared.
- The release workflow (`.github/workflows/release.yml`) has **not run yet**: the build on Ubuntu 22.04 (x86_64 and aarch64), the glibc 2.35 check and the release upload are untested until the first tag is pushed.
- The nix package was **not rebuilt after the explain work** on the author's machine: `nix build .#pulse`, `.#pulse-tui` and the new `.#pulse-explain` (flake.nix) were not built there. CI (`.github/workflows/nix.yml`) now builds `.#pulse` and `.#pulse-explain` and runs the test suite from the dev shell (including `ct007.rs`, which calls `cargo tree --offline`); the first CI run is the verification and has **not run yet**. The packages no longer run the tests in the nix sandbox.

## Repository

- `crates/pulse-core`: sampling, history, cgroup tree, process actions, theme, debug format. No toolkit code.
- `crates/pulse-scene`: the shared scene, key map, layout and process-row logic.
- `crates/pulse-gui`, `crates/pulse-tui`: the two front ends.
- `crates/pulse`: the command line. `crates/pulse-explain`: the opt-in `explain` runner (std only, no network crate).
- `scripts/README.md`: every script. `specs/001-pulse/`: spec, plan, tasks, test cases, measurements, evidence.
- Gates: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, `scripts/check-lines.sh` (no `.rs` file over 200 lines), `nix build`.

## Licence

MIT, see `LICENSE`.
