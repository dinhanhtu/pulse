# Measurements: why slow (FR-025, FR-026)

Method as in 001: a release build under a private headless `cage -d` compositor, 60 s of utime+stime
after a settle (20 s), all cards folded, default 1 s interval, clean state directory
(`scripts/idle-run.sh --folded`). The TUI runs inside kitty and the child process is measured, not
kitty. Load and CPU pressure are recorded because the host is not quiet; the limit is 1.0%.

## Baseline: before the sampler knows about diag

`/tmp/pulse-base-bin` was built from the tree with `diag` present but not wired into the sampler, so
it is behaviourally the 001 binary.

| reading | cpu % | ticks | ctx switches/s | load1 start - end | cpu psi some avg10 start - end |
|---|---|---|---|---|---|
| window, folded, run 1 | 0.466 | 28 | 5.2 | 14.03 - 5.78 | 5.26 - 2.32 |
| window, folded, run 2 | 0.450 | 27 | 5.5 | 4.64 - 2.78 | 1.71 - 1.93 |
| TUI, folded, run 1 | 0.833 | 50 | 71.9 | 2.64 - 4.99 | 2.60 - 1.61 |
| TUI, folded, run 2 | 0.916 | 55 | 73.2 | 11.26 - 8.94 | 1.96 - 3.00 |

001 reference: window 0.40-0.53%, TUI 0.77-0.88%. A first TUI attempt measured the `kitten` helper
instead of the TUI (0 ticks); `idle-run.sh` now picks the child by command line, and the attempt is
not in the table.

## Feature binary: folded and card open

Binary `target/release/pulse`, built after the last code edit (the TUI chartless-card layout fix).
Settle 20 s for both front ends, 60 s measured, default 1 s interval. "Open" is
`scripts/idle-run.sh --expand why`, which seeds a private `ui.toml` with only the Why card expanded.
The host is shared and was busy throughout (load1 6 - 45, cpu psi 6 - 38 %), so every row carries
its load; the notes below say what that does to the margin.

| reading | cpu % | ticks | ctx switches/s | load1 start - end | cpu psi some avg10 start - end |
|---|---|---|---|---|---|
| window, folded, run 1 | 0.497 | 30 | 6.5 | 45.02 - 22.72 | 33.98 - 19.72 |
| window, folded, run 2 | 0.466 | 28 | 7.7 | 19.30 - 13.87 | 9.30 - 12.90 |
| TUI, folded, run 1 | 0.799 | 48 | 78.9 | 10.85 - 6.77 | 6.10 - 6.16 |
| TUI, folded, run 2 | 0.848 | 51 | 87.1 | 11.79 - 15.00 | 34.78 - 37.58 |
| window, Why open, run 1 | 0.766 | 46 | 6.2 | 12.53 - 9.52 | 9.24 - 10.48 |
| window, Why open, run 2 | 0.783 | 47 | 6.7 | 12.05 - 14.04 | 11.27 - 13.53 |
| TUI, Why open, run 1 | 0.983 | 59 | 84.4 | 7.68 - 8.29 | 5.76 - 5.73 |
| TUI, Why open, run 2 | 1.033 | 62 | 92.4 | 11.13 - 14.51 | 7.72 - 6.71 |

Reading the table:

- **Folded (FR-025, the hard limit): both front ends are under 1.0% in both runs** (window 0.47 - 0.50,
  TUI 0.80 - 0.85) and level with the baseline above (window 0.45 - 0.47, TUI 0.83 - 0.92). Folded the
  sampler reads no diag source at all (counter test `crates/pulse-core/src/sampler/tests_diag.rs`); this is the evidence that the
  feature costs nothing while the card is closed.
- **Open: the card itself costs about +0.3 percentage points in the window** (0.77 - 0.78 against
  0.47 - 0.50 folded) **and about +0.15 - 0.2 in the TUI** (0.98 - 1.03 against 0.80 - 0.85). The TUI
  open total straddles 1.0% (run 2 is 1.033%), but the TUI's own folded floor is already 0.80 - 0.92%
  (it redraws every second and wakes about 80 times a second, as in 001), so the Why card's share is
  the increment, not the total. The increment is far below 1.0%, but the TUI open total straddles the limit, so on the user's instruction **ADR-011 is written** as a record extending ADR-007 (the open card is an accepted exception in both front ends; the limit is not loosened).
  `[INFERENCE]` The read itself accounts for little of it: the spike (`spike-results.md`) measured
  0.41 - 0.59 ms p50 per whole `read_sample` (wall time), one read per cycle pair, which is about
  0.03% of a core; the rest is repainting the card's text.
- Noise: the host never calmed (see load and psi above); one run differs from its twin by up to 0.05
  percentage points with no change of code, so a gap smaller than that is not a result.
  `[INFERENCE]` that 1.0% is a limit to hold with this margin only on a quiet host. There is no quiet-host
  figure; a quiet-host re-measurement is still wanted (ADR-011).

## What the measurement caught

- The first two attempts used `~/.cache/pulse-target/release/pulse`, a stale 001 build, and showed no
  Why card in their screenshots. They are discarded and not in any table.
- The first valid card-open window runs read **4.479%** (load1 28 - 41, psi 71 - 77) and **4.181%**
  (load1 21 - 16, psi 17 - 9) with 61 - 63 context switches/s against about 6 folded. Cause: the window
  kept its 350 ms chart-slide repaint (about 60 frames per second after each sample) for any expanded
  card, including the Why card, which has no chart. Fixed in `pulse-gui/src/app/mod.rs` (only a card
  with a chart slides), test-first: `an_open_card_without_a_chart_requests_no_further_frame` failed
  with a repaint delay of 0 ns, then passed. The window rows above are after the fix.
- A first TUI open run printed an empty pid and `idle-run.sh: usage` under heavy load: the kitty child
  was looked up after a fixed `sleep 2`. `idle-run.sh` now retries for up to 20 s.
- The first TUI screenshot of the open card showed a six-row blank band between the headline and
  the first row, because the terminal reserved the chart area for a card with no chart. Fixed
  (`pulse-tui/src/cards/detail.rs`, a chartless card's text starts under the value) test-first; the
  TUI rows above are from the binary after that fix.

## Real-model smoke (SC-013, optional)

`scripts/explain-smoke.sh`, one real run, `pulse explain --yes --window 4` through the `ollama` preset with a model that
was already installed (`qwen2.5-coder:3b`; nothing was pulled). It is not part of `cargo test`.

| Quantity | Value |
|---|---|
| Wall time, whole command (4 s observation window included) | 77.5 s |
| Peak resident size, ollama daemon plus its `llama-server` child, 0.5 s samples | 2099 MiB |
| Processor reported by `ollama ps` while loaded | 100% CPU (the daemon here offers no Vulkan; I did not change its configuration) |
| Exit code | 0 |
| Load on the host | load1 about 46, CPU pressure `some avg60` about 45 |

- The host was heavily loaded by other work, so the wall time is an upper bound, not a typical value. An earlier run
  took 63 s and an even earlier one 207 s (load1 63) on the same model; they are not comparable.
- The first two runs reported 53-55 MiB because the sampler counted only processes named `ollama*`; the model runs in a
  `llama-server` child. The script was fixed and the 2099 MiB figure is from the third run. The pulse soft cap does not
  see this memory (documented limit: the model lives in the daemon, outside the cap).
- CPU against Vulkan: not compared. Only the CPU path was available, so no Vulkan number exists.
- No accuracy claim is made. The output was not judged for correctness.

## Folded idle after the explain work (phases 7 to 9)

Binary `target/release/pulse`, default features (so without `explain`), built after the last code edit of the
explain work. `scripts/idle-run.sh --folded`, settle 20 s, 60 s measured, default 1 s interval. The explain work
touches no sampling, drawing or idle code; this is the re-measurement the plan asked for.

| reading | cpu % | ticks | ctx switches/s | load1 start - end | cpu psi some avg10 start - end |
|---|---|---|---|---|---|
| window, folded, run 1 | 0.566 | 34 | 7.5 | 49.32 - 34.99 | 16.49 - 15.06 |
| window, folded, run 2 | 0.533 | 32 | 7.2 | 26.50 - 24.65 | 9.44 - 9.83 |
| `pulse tui`, folded, run 1 | 0.909 | 55 | 93.5 | 34.12 - 31.00 | 70.65 - 9.88 |
| `pulse tui`, folded, run 2 | 0.794 | 48 | 82.0 | 34.18 - 22.45 | 49.85 - 10.28 |

- All four are under the 1.0% limit, which was not loosened. The terminal front end's run 1 (0.909%) leaves a
  margin of 0.09 points on a host with load1 20 to 50, so on a quiet machine it is expected to be lower; that
  is `[INFERENCE]`, the host was never quiet.
- The numbers are in the same range as the 0.47 - 0.50 (window) and 0.80 - 0.92 (terminal) of the earlier
  folded readings; the difference is within the run-to-run spread seen there.
- `cargo tree -p pulse`, `-p pulse-gui` and `-p pulse-tui` (default features) do not list `pulse-explain`
  (`crates/pulse-explain/tests/ct007.rs` asserts it). The opt-in
  `explain` build was not measured for idle: `pulse explain` is a one-shot command and the window and terminal
  paths do not call it.

## Success criteria SC-001 to SC-014, after the last edit

Each line states what was run and what it showed. "Met" means the stated limit was met under the stated
conditions; the host was never quiet.

| SC | Result | Evidence |
|---|---|---|
| 001 folded idle | Met: window 0.47 - 0.57 %, terminal 0.79 - 0.91 % (limit 1.0 %), 0 diag file opens while folded | the two tables above; counter test `crates/pulse-core/src/sampler/tests_diag.rs` |
| 002 card open alone | **Not met for the terminal total** (0.98 - 1.03 %), window 0.77 - 0.78 %; recorded and accepted as ADR-011, limit not loosened | table above, ADR-011 |
| 003 one cycle at most 4 ms | Met in the spike: 0.41 - 0.59 ms p50 per whole read (wall time), on this host, not the reference laptop | `spike-results.md` |
| 004 raising and non-raising fixture per finding type | Met, tests green | `crates/pulse-core/src/diag/rules/tests*.rs`, `ct006.rs` |
| 005 every source absent | Met, tests green | `ct006.rs` `a_host_that_exposes_nothing_marks_every_source_unavailable`, `why/` tests |
| 006 flicker bound | Met, tests green | `diag/hysteresis/tests.rs` |
| 007 parity of wording | Met, tests green (3 diagnoses) | `crates/pulse/tests/parity_why.rs` |
| 008 scrubber property test | Met: 1200 hostile cases, prompt equals its benign twin, only template words, at most 2048 bytes, ASCII | `crates/pulse-explain/tests/ct007.rs` |
| 009 failure matrix | Met: exit 5, 6, 7 (non-zero and memory cap), 8, 9; child gone, no zombie | `crates/pulse-explain/tests/runner_matrix.rs`, `crates/pulse/tests/explain_cli.rs`, `explain_ctrl_c.rs` |
| 010 privacy | Met: window, terminal (card open) and `explain` traces pass; net, read and write injection fail the explain trace | `scripts/privacy-strace.sh`, README Privacy |
| 011 no privilege | Met: no `sudo`, `pkexec`, `setuid` in code or scripts (the one mention is the test that forbids them); all tests ran as a normal user | `crates/pulse-core/tests/ct006.rs` |
| 012 gates | Met: fmt, clippy `-D warnings` (default, `--features explain`, `--no-default-features`), `cargo test --workspace` with and without the explain feature, `check-lines.sh`; `Cargo.lock` gains only the `pulse-explain` member (its dependencies `pulse-core`, `rustix`, `serde`, `toml` were already locked). One run of `live_unit_cpu_matches_cgroup_counters` failed on the loaded host and passed on re-run, as it does in the nix build skip list | gates log in the report |
| 013 real-model smoke (optional) | Run once, valid: 77.5 s, peak 2099 MiB, CPU only; **no Vulkan comparison, no accuracy claim** | section "Real-model smoke" |
| 014 docs | Met: README, ADR-009 and ADR-010 each have a section checked against what was built, and the README lists what is not claimed | `README.md`, `docs/decisions/` |

## Nix build: not run

`nix build .#pulse` and `.#pulse-explain` were started three times and each was interrupted (twice by process
restarts, the last one stopped on the user's instruction because it overloaded the host); none finished. After
Part 2 the nix package was therefore **not built** on the author's machine. Update: `flake.nix` now sets
`doCheck = false` for the packages (the sandbox test phase is what overloaded the host), and
`.github/workflows/nix.yml` builds `.#pulse` and `.#pulse-explain` in the cloud and runs fmt, clippy and the test
suite (default and `--features pulse/explain`, including `ct007.rs` and `explain_cli`) from the dev shell. The
first CI run is the verification of the new `pulse-explain` package (`cargoFlags = --features explain`) and has
**not run yet**. Until then, cargo builds, clippy and tests above are the only build evidence.
