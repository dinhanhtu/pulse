# Scripts

All commands run inside `nix develop` (the flake sets the window libraries and the Vulkan ICD).

| Command | What it does |
|---|---|
| `cargo fmt --all --check` | formatting gate |
| `cargo clippy --workspace --all-targets -- -D warnings` | lint gate |
| `cargo test --workspace` | unit, fixture and golden-image tests |
| `scripts/check-lines.sh` | fails if a `*.rs` file is over 200 lines |
| `scripts/capture-fixtures.sh` | refreshes `crates/pulse-core/tests/fixtures/` from this machine; the result must be generalised by hand before it is committed (see the header of the script) |
| `scripts/idle-cpu.sh <pid> [seconds]` | the process's own CPU time over a window, fails above 1.0% |
| `scripts/frame-time.sh <log>` | reads the `pulse: debug frames` line of a `--debug` log; fails over the SC-003 limit |
| `scripts/debug-window.sh [wayland\|x11]` | the window with `--debug` in a private cage: checks the backend and frames lines (BE-022, TC-016) |
| `scripts/privacy-strace.sh <window\|tui\|explain> [secs] [--inject net\|read\|write]` | QA-018: strace of pulse alone for FR-036 (no internet socket, no read outside `privacy-allow.txt`, no write but `ui.toml`); `--inject` must FAIL |
| `scripts/privacy-check.sh <strace-log> <ui.toml> <allow-file>` | reads one `strace -f -y` trace and lists every FR-036 violation (used by `privacy-strace.sh`) |
| `scripts/explain-smoke.sh` | optional, never part of `cargo test`: one real `pulse explain` run against a local ollama model; skips when ollama or the model is missing and pulls nothing. `PULSE_BIN` must be built with `--features explain` |
| `scripts/privacy-allow.txt` | the paths a pulse process may read (libraries, `/proc`, `/sys`, fonts, GPU device nodes); writes are allowed only to `ui.toml` and its `.ui.toml.<pid>.tmp` |
| `scripts/headless-cage.sh <cmd...>` | runs a command as the only client of a private headless `cage`; nothing reaches the user's session |
| `scripts/term-drive.sh <kitty\|ghostty\|foot\|window> <steps> <cmd...>` | types keys and takes screenshots inside the private cage (steps: `wait`, `keys`, `shot`, `mode`) |
| `scripts/qa-display.sh <wayland\|x11> <scale> <out.png> [--no-fonts]` | QA-020: the window at one display scale (real compositor scale on Wayland, `WINIT_X11_SCALE_FACTOR` on X11), optionally without host fonts |
| `scripts/qa-instances.sh [shot.png]` | QA-020: two windows at once with separate state directories; each must save its own choice |
| `scripts/contrast-table.sh [theme.rs]` | QA-021: WCAG contrast of every palette token on every surface; exit 1 below the bar |
| `scripts/qa-walk.sh <window\|tui> <prefix>` | QA-021/QA-022: keyboard-only run (fold a card and a process group, filter, renice, terminate, theme, quit) and a restart, with screenshots and PASS/FAIL lines; steps are in `qa-walk-window.steps` and `qa-walk-tui.steps`; it re-runs itself in a transient user scope `demo` so the shots show that unit name |
| `scripts/idle-run.sh [--folded \| --expand CARD] [--term kitty] [--shot PREFIX] <settle> <secs> <bin> [args]` | idle CPU of a GUI or TUI process under the private cage. `--folded` starts from an empty state dir (every card folded, the spec definition of idle); `--expand why` starts with that card open (the cost of reading its sources); `--term kitty` runs `<bin> tui` in kitty and measures the binary, not kitty; `--shot` saves a start and an end screenshot of the private output to prove the state |
| `scripts/idle-ladder.sh`, `idle-cpu.sh` | the idle ladder and the single-process measurement behind `idle-run.sh` |
| `scripts/make-diag-fixtures.sh` | writes the generic `/proc`, `/sys` and cgroup trees of the "why slow" readers to `crates/pulse-core/tests/fixtures/diag/<case>/` (calm, busy-cpu, busy-mem, amd-gpu, intel-gpu, held-back, throttled, bare, malformed) and scans them for private data |
| `scripts/diag-fixtures-scan.sh <dir>...` | fails when a fixture holds a `/home` path, this user or host name, an e-mail, a UUID or an IPv4 address |
| `scripts/diag-cost.sh [rounds]` | release-mode p50/p95/max wall time of each "why slow" source and of the whole read (default 200 rounds); the numbers are in `specs/002-why-slow/spike-results.md` |
| `scripts/cgtop-compare.sh`, `history-vs-proc.sh`, `cover-test.sh` | TC-017 unit tree against systemd, TC-008 history against `/proc`, R2 covered-window probe |
| `scripts/term-matrix.md` | the terminal matrix: what was driven, what was not |

Measurements use the target process's own `utime+stime` from `/proc/<pid>/stat`, never system
load, so a busy host does not change the number. The script also records the load average and
CPU pressure at the start and end, so a noisy run can be recognised and repeated.
