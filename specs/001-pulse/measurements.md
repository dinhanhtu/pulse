# Measurements

All figures are from the dev host while heavily loaded. Each carries its load and CPU pressure.

## TC-013 / QA-007: frame time while toggling a card (Phase 4)

- Method: release `pulse --no-state --debug` under the private headless `cage -d` compositor (not the user's
  display, not a real vsync), 20 scripted Enter toggles on the CPU card (10 expand/collapse cycles, 0.7 s apart,
  16 cores). Keys injected with `wtype` inside cage; `q` closes the window and `--debug` prints the frame report.
- The limit is p99 < 16.7 ms at 60 Hz on the user's display. That was NOT measured.

| run | frames | p50 ms | p99 ms | max ms | dropped (>17.2 ms) | load1 before / after | cpu psi some avg10 before / after |
|-----|--------|--------|--------|--------|--------------------|----------------------|-----------------------------------|
| 1   | 552    | 16.05  | 24.37  | 83.11  | 17                 | 45.3 / 33.4          | 30.0 / 7.5                        |
| 2   | 552    | 16.05  | 20.42  | 96.89  | 16                 | 33.4 / 24.3          | 7.5 / 3.6                         |

- Result: the p99 target is not met in this environment. p50 sits on the 60 Hz cadence.
- Own frame cost (release, one thread, egui layout + tessellation over 600 frames of an animating 16-core card,
  load ~60): p50 0.21 ms, p99 4.2 ms, max 29.5 ms. The p99 misses track scheduler contention, not paint work.
  The same bench was a throwaway and is not kept.

## Idle CPU (FR-016 / TC-018, limit 1.0 %)

60 s window after 20 s settle, utime+stime of the real GUI under cage, Phase 4 build.

| reading | cpu % | load1 start / end | cpu psi some avg10 start / end |
|---------|-------|-------------------|--------------------------------|
| 1       | 0.697 | 74.2 / 43.5       | 87.2 / 26.0                    |
| 2       | 0.616 | 39.0 / 34.2       | 17.5 / 23.1                    |

Phase 3 reading was 0.466 % (load ~20).

### Phase 5 build (process panel added, folded: the spec definition of idle)

60 s window after 20 s settle, release `pulse --no-state --debug` under cage, all cards and the process panel
folded, so no `/proc` scan runs (BL-008).

| reading | cpu % | ticks | ctx switches/s | load1 start / end | cpu psi some avg10 start / end |
|---------|-------|-------|----------------|-------------------|--------------------------------|
| 1       | 0.500 | 30    | 6.2            | 30.95 / 22.64     | 10.64 / 9.51                   |
| 2       | 0.600 | 36    | 7.5            | 29.18 / 26.32     | 55.36 / 37.98                  |

Both pass the 1.0 % limit. The host was loaded (load1 22-31), so the numbers are upper-bound-ish, not quiet-host
figures. The panel open (scanning `/proc` every sample) is not an idle state and was not measured here.

## cgtop comparison (QA-008 / TC-017, `scripts/cgtop-compare.sh`)

Two runs on the loaded host (load1 35.6 / 35.5, cpu psi some avg10 62.6 / 61.4), probe and `systemd-cgtop -b`
started together, `systemd-cgls` read just after.

| run | units pulse / cgtop | only in pulse / only in cgtop | pid pairs pulse / cgls | only pulse / only cgls | cpu compared | max diff | over 2 pp + 1 % |
|-----|---------------------|-------------------------------|------------------------|------------------------|--------------|----------|-----------------|
| 1   | 126 / 146           | 1 / 21                        | 408 / 399              | 15 / 6                 | 55           | 6.25 pp  | 0               |
| 2   | 126 / 146           | 1 / 21                        | 404 / 397              | 10 / 3                 | 55           | 6.97 pp  | 2 (3.2 pp on 115 %, 4.5 pp on 221 %) |

- The 21 units only cgtop lists are empty mount cgroups pulse hides; the one only pulse lists is
  `systemd-udevd.service/udev`.
- Pid differences are process churn between the two reads on a busy host. The two CPU misses are about 3 % of
  the value: the two tools sample different, offset one-second windows. The same-instant check against the
  kernel counters (`live_unit_cpu_matches_cgroup_counters`) is the authoritative one. This comparison was NOT
  made on a quiet host.

## Phase 6 (QA-009 / TC-014 / TC-015): folded, panel open, covered with the panel open

Release `pulse --no-state --debug` under the headless `cage -d` compositor (WLR_BACKENDS=headless), 60 s window by
`scripts/idle-cpu.sh`, window 1280x720. Folded: 12 s settle, nothing open. Panel open: `/` pressed after 12 s, so the
process panel is open and scanned every sample. Covered: panel open, then a second fullscreen `pulse` started over it
for the whole 60 s window (cage gives the newest window the whole output).

| state            | run | cpu % | ticks | ctx/s | load1 start / end | cpu psi some avg10 start / end | limit 1.0 % |
|------------------|-----|-------|-------|-------|-------------------|--------------------------------|-------------|
| folded           | 1   | 0.650 | 39    | 7.5   | 32.77 / 30.10     | 22.11 / 16.09                  | pass        |
| folded           | 2   | 0.500 | 30    | 6.0   | 14.25 / 16.22     | 7.94 / 15.90                   | pass        |
| panel open       | 1   | 2.599 | 156   | 9.9   | 14.83 / 11.96     | 19.83 / 9.35                   | over        |
| panel open       | 2   | 2.864 | 172   | 14.1  | 14.52 / 11.57     | 23.03 / 4.90                   | over        |
| covered, panel   | 1   | 0.150 | 9     | 3.1   | 8.28 / 6.89       | 3.13 / 6.14                    | pass        |
| covered, panel   | 2   | 0.200 | 12    | 3.1   | 9.19 / 9.64       | 9.49 / 20.06                   | pass        |

- SC-001 defines idle as all cards collapsed: met, twice (0.650 and 0.500 %).
- Panel open is not the SC-001 idle state, but QA-009 asks for it against the same budget. It is over 1.0 % in both
  runs (2.6 and 2.9 %). The cost is the per-sample `/proc` scan plus the table rebuild (profiled below, "Panel-open profile").
  Whether a panel-open figure must also meet 1.0 % is not stated by the spec; the user is asked.
- Covered: `WAYLAND_DEBUG=client` showed A commits 8 (run 1) and 10 (run 2) times in the 70 s it was covered
  (65 and 62 in the 70 s before, 19 and 22 in the 70 s after), and CPU fell to 0.15-0.20 %. cage withholds frame
  callbacks from a covered window and sends no occluded state, so a covered window is detected by eframe running
  `logic` with no frame between (see `app/mod.rs`). Hyprland behaviour is not measured.
- A first panel-open attempt pressed `/` without the Shift_L priming and the panel never opened; those runs
  (0.367 / 0.467 % folded-looking) are discarded, not reported as panel-open.

## Panel-open profile (BG fix b)

`cargo run --release -p pulse-gui --example profile -- 100` (395 processes). Each phase is timed in on-CPU
nanoseconds from `/proc/thread-self/schedstat`, so host load does not inflate it (load1 12.8 -> 20.6, CPU psi
avg10 12.5 -> 25.2 during the run; resolution about 1 ms, so only the means are reliable for the small phases).

| Phase | Median | Mean | p90 |
|---|---|---|---|
| `Scanner::scan` | 11.39 ms | 10.73 ms | 14.66 ms |
| `CgroupReader::table` | 4.82 ms | 4.50 ms | 6.46 ms |
| `proc_rows` (scene) | 0 | 0.42 ms | 1.00 ms |
| `Sampler::sample`, no procs | 0 | 0.20 ms | 0.99 ms |
| egui layout, panel open | 0 | 0.44 ms | 1.00 ms |
| egui tessellate | 0 | 0.06 ms | 0 |

Scan plus cgroup table is about 15.2 ms per sample = about 1.5 % of a core at the 1 s default; everything on the
UI side is about 0.5 ms. `strace -c` of 20 passes: 37 839 `read`, 19 952 `openat`, 6 495 `statx`, about 1 900 reads
per pass; the cost is kernel time in `/proc/<pid>/stat` and in `cpu.stat` (which flushes the cgroup rstat tree).

Panel open, search box focused, release, cage 1280x720, 60 s utime+stime, quiet host:

| Run | CPU % | Load1 start / end | CPU psi avg10 start / end | Ticks |
|---|---|---|---|---|
| 1 | 2.132 | 4.42 / 2.24 | 2.19 / 2.69 | 128 |
| 2 | 2.132 | 2.87 / 2.46 | 3.69 / 2.72 | 128 |

Panel open with the box unfocused (30 s, load1 10.7 / 7.7): 2.231 % against 2.164 % focused (load1 16.5 / 11.9).
The text-cursor blink is therefore not a cost: the extra frames are not what the extra CPU is.

Model: folded 0.5-0.65 % + scan 1.07 % + cgroup table 0.45 % + rows/layout about 0.1 % = about 2.1-2.3 %, equal to
the measurements. Nothing is left unexplained, and about 93 % of the panel-open extra is the kernel-bound scan.

Decision: the only change that reaches 1.0 % is scanning every 2 s while the panel is open. `ct001.rs`
(`procs.is_some()` on each of three consecutive samples) and TC-009 pin "visible means `procs` on every cycle", so
that is a CT-001 change and was not made. Trimming the cgroup reads to open+read+close would save about 480
syscalls of about 19 000 (under 3 %), too little to ship. Not changed.

## cgtop comparison, hardened script (BG fix d)

`scripts/cgtop-compare.sh` now exits 1 on any of: a unit-set difference beyond the documented exclusions, a pid
membership difference beyond the churn allowance, or a unit CPU outside 2 pp + 1%. Rules and numbers are in the
script header. Quiet host (load1 1.4-1.7, CPU psi some avg10 2-5), 9 live runs after the final change:

| check | result |
|---|---|
| unit set | 121 pulse / 141 cgtop; 21 cgtop-only = empty mount/swap/socket/slice cgroups (not only mounts: `cockpit.socket`, `dev-zram0.swap`, five template `.slice`), 1 pulse-only = the udev child. Same in every run. |
| membership | 390 pairs; after excusing 7 zombies (listed by pulse, not by cgls) 1-2 pulse-only and 1-4 cgls-only. Allowance: max(5, 2%) = 7 per side. |
| CPU | 3 of 9 runs pass (max diff 0.93-1.76 pp); the 6 failures are on `user.slice`, `user@1000.service`, one more `app.slice` service (4.6-115 pp). |

- The old note "pulse-only 10-15 pairs are churn" was wrong in part: about 7 of them are zombies every run.
- The CPU check compares two one-second windows of different tools on a host whose user slice swings between
  about 100 and 600 % within seconds, so an offset of a few hundred ms fails it. Best alignment found: probe cycle 2
  with cgtop's third block (3 runs, max 9.2 / 3.6 / 1.3 pp); probe cycle 3 gave 14-229 pp and cgtop's second block
  33-220 pp. The authoritative same-instant check stays `live_unit_cpu_matches_cgroup_counters`.
- Failure paths proven with crafted captures of a passing run (`FROM=dir`): bogus unit only in pulse, a real unit
  removed from pulse (cgtop-only non-empty), 30 invented pids, 30 pid lines removed from cgls, 6 invented pids pass and 7 fail
  (the allowance edge), a unit CPU set to 40 % against 1.9 %.

## Final-binary idle CPU (after Phase 7, BG fix b re-measure)

Release `pulse` built after the last source change (Phase 7 dialog, item (a) polish), run under a
private headless cage at 1280x720, 60 s of utime+stime per run (`scripts/idle-cpu.sh`). Host load
is high on every run, so the figures carry it; the sampler's own per-pass cost does not depend on it.

| State | Run | CPU % | Ticks | Load1 start / end | CPU psi avg10 start / end |
|---|---|---|---|---|---|
| folded | 1 | 0.449 | 27 | 19.96 / 17.49 | 16.81 / 16.78 |
| folded | 2 | 0.400 | 24 | 8.25 / 6.86 | 3.95 / 5.88 |
| panel open (`/` pressed) | 1 | 2.549 | 153 | 19.49 / 11.37 | 6.25 / 5.29 |
| panel open (`/` pressed) | 2 | 2.780 | 167 | 16.02 / 11.31 | 7.45 / 8.86 |

- Folded passes the 1.0 % limit (CT-001 idle budget) with the dialog, selection and menu code in.
  The idle path is unchanged: with the panel folded `Dialog::show` and `Acts` do nothing and request
  no frame.
- Panel open stays at about 2.5-2.8 % against the 1.0 % limit, as profiled in "Panel-open profile
  (BG fix b)" above (those runs used the binary from before item (a)): the cost is the 1 s process
  scan (about 17 ms of CPU per pass). The only fix that reaches the limit is a CT-001 change (scan
  every 2 s while the panel is open); it is NOT made and waits for a decision.

## Panel-open idle after the 2 s scan (CT-001 1.4, ADR-006)

Release `pulse` built after the cadence change, headless cage at 1280x720, panel opened with `/`
(subtitle reads `122 units · every 2 s`), 60 s of utime+stime per run (`scripts/idle-cpu.sh`). The
host was at load 16-32 (CPU psi avg10 14-42 %), so the figures include scheduler and cache
pressure; before the change the same method gave 2.549 / 2.780 %.

| State | Run | CPU % | Ticks | Load1 start / end | CPU psi avg10 start / end |
|---|---|---|---|---|---|
| panel open, scan every 2 s | 1 | 2.181 | 131 | 32.38 / 20.85 | 42.03 / 19.73 |
| panel open, scan every 2 s | 2 | 2.164 | 130 | 22.31 / 15.69 | 21.08 / 20.27 |

Result: FAIL. 2.18 and 2.16 % against the 1.0 % limit, 1.16-1.18 percentage points over. The change
removed about 0.4-0.6 pp, not the 1.2-1.4 pp that "half the scans" predicted.

Where the 60 s went (per-thread utime+stime from `/proc/<pid>/task/*/stat`, panel open, load1 about
22, psi avg10 14-30 %): `pulse-sampler` 68 ticks (1.13 %), `pulse` (UI and compositor I/O) 42 ticks
(0.70 %), `pulse-slow` 7 ticks (0.12 %); 1.95 % in all. The sampler thread alone is 11.3 ms per
second, about 22 ms per 2 s scan period.

Profile now (`cargo run --release -p pulse-gui --example profile`, on-CPU ns, load1 21, psi avg10
30 %): `/proc` scan 16.2 ms, cgroup table 8.2 ms, `proc_rows` 1.0 ms, a cycle without the scan 0.4
ms, egui layout 1.0 ms. These are about 1.5 x the earlier quiet-host figures (11.4 + 4.8 ms) for the
same code, which is the host load; per pass the scan is 17-25 ms of CPU.

Reading: the floor with the panel open is about 0.45 % (folded, UI and slow thread) plus the scan
share. One pass per 2 s is 0.85-1.25 % on its own, so with the 0.45 % base the panel cannot get
under 1.0 % at a 2 s period on this host. A period of about 6 s would, or a cheaper pass. Nothing
further is changed: the next step waits for a decision.

## Folded idle after Phase 8 (FE-012: saved layout, `t` theme key)

Release `pulse` built after the last source change (state load/save, theme key, the 1.4 cadence),
headless cage 1280x720, `--no-state`, nothing pressed, 60 s of utime+stime per run.

| State | Run | CPU % | Ticks | Load1 start / end | CPU psi avg10 start / end |
|---|---|---|---|---|---|
| folded | 1 | 0.400 | 24 | 11.75 / 10.07 | 3.74 / 4.38 |
| folded | 2 | 0.466 | 28 | 9.67 / 9.92 | 5.35 / 5.32 |

Folded passes the 1.0 % limit. The saved-layout check builds a small settings value and compares it once per drawn frame (one frame per sample), which is not visible next to the 0.4 % base.

## Idle definition and the accepted exception (ADR-007)

Idle in SC-001, SC-002 and FR-016 means every card folded. That state is measured above.

| State | CPU % (60 s utime+stime) | Load1 start / end | psi some avg10 start / end | vs 1.0 % |
|---|---|---|---|---|
| folded, after Phase 8, run 1 | 0.400 | 11.75 / 10.07 | 3.74 / 4.38 | pass |
| folded, after Phase 8, run 2 | 0.466 | 9.67 / 9.92 | 5.35 / 5.32 | pass |
| Processes panel open, 2 s scan, run 1 | 2.181 | 32.38 / 20.85 | 42.03 / 19.73 | over by 1.18 points |
| Processes panel open, 2 s scan, run 2 | 2.164 | 22.31 / 15.69 | 21.08 / 20.27 | over by 1.16 points |

The open panel is an accepted exception chosen by the user, for both front ends (extended to `pulse tui` on 2026-12-22, ADR-007; B measured 1.60 to 1.63 %, "Phase 11 / QA-017" below). One `/proc` plus cgroup pass is 17 to 25
ms of CPU, so the cost cannot fall under 1.0 % at a period near the 2 s floor, which stays.

Conditions: headless cage with software rendering (not the user's Hyprland and iGPU, so the UI share
of 0.70 % may be lower on real hardware [INFERENCE]); the host was never quiet (load1 10 to 32, CPU
pressure 4 to 42 %). There is no quiet-host figure.

## Terminal front end idle (Phase 9, `pulse tui`, TC-026 / SC-002, limit 1.0 %)

Release `pulse --no-state tui` in kitty under the headless cage, all six cards folded (the only
state B has in Phase 9), 12 s settle, then 60 s of utime+stime of the `pulse` process (not
kitty) from `/proc/<pid>/stat`, with `scripts/idle-cpu.sh`.

| Run | CPU % | Ticks | Ctx switches/s | Load1 start / end | CPU psi avg10 start / end | vs 1.0 % |
|---|---|---|---|---|---|---|
| 1, first build | 1.249 | 75 | 170.8 | 11.84 / 15.75 | 4.19 / 4.90 | over |
| 2, base64 rewritten, `take()` for the opaque pixmap | 1.233 | 74 | 158.9 | 22.48 / 11.34 | 5.50 / 4.67 | over |
| 3, same build | 1.216 | 73 | 161.5 | 10.75 / 6.52 | 9.33 / 3.63 | over |

**B folded did not meet the 1.0 % limit at that time** (fixed by the 2 s chart cadence, ADR-008, below). The panel-open exception (ADR-007) was then written for the window only; since 2026-12-22 it covers both front ends, but it never covered the folded state. Image placements: 192 in 32.0 s, 6.0 per second (limit 30), one per card per sample.

Where the time goes (a pty drained by a script, no kitty, 40 s, load1 12 to 42, build before and after
the two changes): user 0.77 % to 0.575 %, sys 0.55 % to 0.475 %; 1.12 MB/s leaves the process. Micro-bench of one 390x95 chart:
tiny-skia render about 0.9 ms (stroke about 0.5 ms, fill about 0.4 ms), base64 0.2 ms, place 0.3 ms.
`LineJoin::Bevel` and a no-AA fill were tried and did not change the render time. The rest is
the pty write of 6 images of about 200 KB (base64 of 390x95x4 bytes) per second.

research.md predicted "a few tens of KB" per chart; with real cell sizes (about 10x19 px)
each chart is 148 KB raw. The levers that remain, none taken because each changes a stated behaviour:
kitty zlib (`o=z`) or shared-memory (`t=s`) transmission, which adds keys to CT-005 (research.md
parked this "unless the budget fails"); redrawing each chart every second sample; or shorter charts
(`CHART_H` 5 to 4 rows, -20 %). Charts that stay flat once the 300-sample history is full hash equal
and are not re-sent; that steady state (after 5 minutes) was not measured.

Conditions: headless cage, software rendering for cage itself, load1 6 to 22 and CPU pressure 4 to 9 %
during the runs, so the figures are an upper bound for a quiet host [INFERENCE].

## Terminal front end idle after the 2 s chart cadence (`pulse tui`, TC-026 / SC-002, limit 1.0 %)

CT-005 1.2 / ADR-008: each chart image is re-sent every `ceil(2 s / interval)`-th sample (every
2nd at 1 s: t = 0, 2, 4 s); text still updates every sample. Same method as the Phase 9 section:
release `pulse --no-state tui` in kitty under the headless cage, six cards folded, 12 s settle,
60 s of utime+stime of the `pulse` process from `/proc/<pid>/stat` (`scripts/idle-cpu.sh`).

| Run | CPU % | Ticks | Ctx switches/s | Load1 start / end | CPU psi avg10 start / end | vs 1.0 % |
|---|---|---|---|---|---|---|
| 1 | 0.766 | 46 | 76.5 | 23.45 / 14.26 | 10.55 / 3.96 | under |
| 2 | 0.833 | 50 | 88.0 | 12.31 / 15.75 | 5.98 / 16.79 | under |

Image placements: 96 in 32.1 s = 3.0 per second (was 6.0), counted by `--debug` in tmux with
passthrough on. The host was loaded in both runs; the measure is the process's own CPU time.
Against the Phase 9 runs (1.216 to 1.249 %) the cut is about one third.

## Folded idle at the end of Phase 10 (both front ends, limit 1.0 %)

Release `pulse` built after the last source change of Phase 10 (process panel, dialog, layout and
resize in B; shared key and visibility logic moved into `pulse-scene`). Headless cage 1280x720,
`--no-state`, nothing pressed, 12 s settle, 60 s of utime+stime of the `pulse` process
(`scripts/idle-cpu.sh`). The window ran through `scripts/idle-run.sh 12 60`; `pulse tui` ran in
kitty (`/tmp/pulse-idle-tui.sh`, same method as the two sections above). Run order: window 1, window 2,
tui 1, tui 2, back to back.

| Front end | Run | CPU % | Ticks | Ctx switches/s | Load1 start / end | CPU psi avg10 start / end | vs 1.0 % |
|---|---|---|---|---|---|---|---|
| `pulse` window | 1 | 0.466 | 28 | 7.3 | 16.84 / 13.41 | 8.16 / 9.08 | under |
| `pulse` window | 2 | 0.466 | 28 | 6.3 | 11.15 / 12.82 | 6.73 / 7.88 | under |
| `pulse tui` | 1 | 0.850 | 51 | 84.1 | 12.33 / 14.81 | 6.43 / 11.26 | under |
| `pulse tui` | 2 | 0.866 | 52 | 93.5 | 16.70 / 16.63 | 7.51 / 7.34 | under |

Against the previous runs: window 0.400 / 0.466 % in Phase 8 (unchanged within the tick
resolution, 1 tick = 0.017 %); `pulse tui` 0.766 / 0.833 % after the 2 s chart cadence, now
0.850 / 0.866 %, about 0.07 points (4 ticks) higher. The cause was not isolated [INFERENCE: per-pass layout planning, the visible-set scan rule, or host
noise (load1 11 to 17 in every run)]. Still under the limit with 0.13 points of margin in the worst run.
Panel-open B was not measured in Phase 10.

## Phase 11 / QA-017: both front ends folded, and `pulse tui` with the Processes panel open (SC-002, TC-026)

Release `pulse` built after the last Phase 11 source change (the terminal front end now saves its layout,
FE-023, and the cursor fix of Step 1). Headless cage 1280x720, 12 s settle, 60 s of utime+stime of the
`pulse` process (`scripts/idle-cpu.sh`). Window: `scripts/idle-run.sh 12 60 <bin> --no-state`. `pulse tui`: in
kitty under the same cage, folded with `--no-state`; panel open by starting with a saved `ui.toml`
(`expanded = ["processes"]`, which also exercises the FE-023 restore) and a screenshot at the start and end of every
run showing the panel open (folded: "Processes ▸ Enter opens the list"). Run order, back to back:
window 1, tui folded 1, tui panel 1, window 2, tui folded 2, tui panel 2.

| Front end, state | Run | CPU % | Ticks | Ctx switches/s | Load1 start / end | CPU psi avg10 start / end | vs 1.0 % |
|---|---|---|---|---|---|---|---|
| `pulse` window, folded | 1 | 0.400 | 24 | 5.7 | 16.41 / 14.63 | 3.84 / 2.22 | under |
| `pulse` window, folded | 2 | 0.533 | 32 | 5.3 | 3.84 / 3.61 | 2.81 / 2.88 | under |
| `pulse tui`, folded | 1 | 0.766 | 46 | 78.1 | 12.45 / 8.82 | 3.75 / 3.30 | under |
| `pulse tui`, folded | 2 | 0.883 | 53 | 79.4 | 3.93 / 3.80 | 2.33 / 2.83 | under |
| `pulse tui`, panel open | 1 | 1.599 | 96 | 75.9 | 7.61 / 4.46 | 2.59 / 3.82 | over by 0.60 |
| `pulse tui`, panel open | 2 | 1.633 | 98 | 69.1 | 3.59 / 8.03 | 2.18 / 2.10 | over by 0.63 |

Image placements per second in kitty (`--debug`, 40 s, kitty's own stderr file): folded 120 in 39.8 s and panel
open 120 in 39.8 s, both 3.0 per second (limit 30, ADR-008 cadence of every 2nd sample at 1 s). The panel
adds text, not images.

Reading:

- SC-002 (folded, 1.0 %): `pulse tui` 0.766 and 0.883 %, window 0.400 and 0.533 %. Both pass. The window's second
  run is 0.07 points above its Phase 10 value and B's second run 0.02 above; 1 tick = 0.017 %. Load was 4 to 16 and the CPU
  pressure 2 to 4 % here, quieter than in Phase 10 (11 to 17).
- B with the panel open is 1.60 to 1.63 %: 0.8 points above its own folded figure and 0.6 over the 1.0 % limit.
  The window with the panel open is 2.13 to 2.18 % (ADR-007, quiet host and loaded host). So B is below the
  figure accepted for the window. The user decided on 2026-12-22 that the ADR-007 exception covers B too (ADR-007,
  "Amendment"); the Phase 9 wording that said otherwise is corrected.
- The cause of B's panel-open extra is the 2 s process scan [INFERENCE: it is the same sampler work as the window's, but
  B's extra (0.8 points) is half the window's (1.6 points); this was not isolated, the host was quieter
  than during the window measurement, and a scan costs less with fewer runnable competitors].
- Two runs each is the minimum asked; the spread is 0.03 points in the panel runs and 0.12 in the folded `pulse tui` runs.

## Phase 12 (QA-018, QA-020, QA-021, BE-022, QA-022, INFRA-008)

All runs are headless under the private `cage -d` compositor, nothing on the user's session. Every evidence file in
`evidence/phase12/` starts with a `host:` line (load average and CPU pressure at the start of the run). The host was
loaded throughout (load 8 to 13, CPU pressure avg10 2 to 13 %). QA-019 (real-session look) is NOT done and not in this section.

### QA-018 / TC-036 / SC-008: privacy under strace (`scripts/privacy-strace.sh`, `privacy-check.sh`)

`strace -f -y` of pulse alone for 60 s, then the checker reads the requested path, not the result.

| run | AF_UNIX | AF_INET/AF_INET6 | write-opens | result |
|---|---|---|---|---|
| window, first run | | 0 | state tmp file, device nodes and `~/.cache/mesa_shader_cache/index` | FAIL (RED) |
| window, after the fix | 5 | 0 | 20, all the state tmp file or device nodes | PASS |
| `pulse tui` | 2 | 0 | 2 | PASS |

- The FAIL was real: Mesa wrote its shader cache and read about 20 cache files inside pulse's own process. Fix:
  `crates/pulse/src/driver_cache.rs` re-executes the window once with `MESA_SHADER_CACHE_DISABLE=true`,
  `MESA_GLSL_CACHE_DISABLE=true`, `__GL_SHADER_DISK_CACHE=0`. Cost: shaders are recompiled at every start. The NVIDIA
  switch is unverified. `qa018-red-before-driver-cache-fix.txt` is a transcription of the first
  failing run, it says so.
- The checker is shown to fail: an injected `AF_INET` socket (tui and window), an injected read outside the allowed
  paths and an injected write each give rc=1 with one named violation (`qa018-inject-*.txt`).

### BE-022 / TC-016: `--debug` (stderr, `pulse: debug <event> key=value ...`)

| front end | sample (final binary) |
|---|---|
| window, Wayland | `frames drawn=21 measured=12 p50_ms=1.6 p99_ms=19.2 max_ms=19.2 dropped=1`; format check PASS. The `frame-time.sh` threshold (p99 <= 20.8 ms, dropped <= 1) would pass. |
| window, X11 | `backend name=x11`, `drawn=38 measured=31 p50_ms=14.3 p99_ms=91.8 dropped=7`; format check PASS. The `frame-time.sh` threshold would FAIL (p99 91.8 ms, dropped 7). |
| tui | `detect result=ok protocol= source= cell_px= tmux= passthrough=`, `detect result=refused reason=timeout`, `frames placed= secs=` (pty tests) |

`debug-window.sh` PASS only means the lines have the documented format and the exit code is 0. These are start-up
frames on a loaded host, not an SC-003 measurement.

### QA-020 / TC-038: scale, instances, refresh rate, missing font

- Scale 1.0 / 1.5 / 2.0, Wayland (real compositor scale via `wlr-randr`) and X11 (`WINIT_X11_SCALE_FACTOR`), 1280x720
  frame: 3 columns at 1.0, 2 columns at 1.5, 1 column at 2.0 (the rest scrolls). All 6 runs rc=0 (`display-*.txt`; the `display-*.png` screenshots were removed from the public repo: they showed a real session).
  Also `crates/pulse-gui/tests/scales.rs` (2 tests, `PULSE_SCALES_OUT=<dir>` writes the PNGs).
- No host fonts (fontconfig file, data dirs and HOME hidden): same layout, same typeface, because the window embeds
  Ubuntu-Light and Hack (`style/mod.rs::fonts`). 2 runs rc=0.
- Two instances (A and B) at once with separate state dirs: each saved its own state (A `expanded = ["cpu"]`, B
  `["memory"]`), both exit 0 (`instances.txt`). The screenshot (removed from the public repo: it showed a real session) showed only B because cage shows one window at a time.
- Refresh rate: unit test `cards/tests_refresh.rs` for 30 / 60 / 144 / 240 Hz. A real refresh change is not possible under
  cage, so no run on a real 144 Hz display. Real hardware scale and multi-monitor are not verified.

### QA-021 / TC-012 / TC-033 and QA-022 / TC-039: keyboard-only walk, both front ends

`scripts/qa-walk.sh window|tui`: fold a card, search, pick a row, renice (Cancel is the default, Esc cancels one
dialog), terminate a second throwaway `sleep`, theme switch, quit, restart on the same state directory. Window: 8 PASS 0
FAIL (the walk now folds and unfolds a process group row from the keyboard, shots 2a-2d, removed from the public repo: they showed a real session), host load 3.50 / pressure avg10 2.44. tui (kitty): 7 PASS 0 FAIL, host load 2.76 / pressure avg10 2.84. Both were re-run on a fixture-only change (no source change) inside a user scope named `demo`, and the group row of the open-state shots is `init.scope` (pid 1 only), so no frame names a unit or process of the host beyond the walk's own `sleep` rows.

- Contrast (`scripts/contrast-table.sh`): every token meets 4.5 (text) or 3.0 (marks) on every surface, both themes. The
  negative control (text_dim 0x4a5058) fails with rc=1.
- Found and fixed, test-first: (1) the window could not pick a process row from the keyboard; (2) process names were
  white on the light theme (`Color32::WHITE` in `fit()`).
- Closed gap: a process GROUP row now folds from the keyboard in the window with the same keys and the same shared
  code (`pulse-scene` `RowCursor` and `keys::want`) as B; Left on a folded group closes the panel, as in B. During a
  search the fold keys leave the groups alone in both. Window keyboard access to every control is covered.
- QA-022 depends on QA-019. It is NOT done on the user's real session; the headless end-to-end is.

### SC-001..SC-011

| SC | Status | Basis |
|---|---|---|
| 001 | met (folded 0.40 / 0.53 %) | Phase 11 table above; panel open 2.13-2.18 % is the ADR-007 exception |
| 002 | met for kitty (0.77 / 0.88 %); NOT measured in foot | panel open 1.60-1.63 % is the ADR-007 exception, now for B too |
| 003 | NOT MET under cage: p99 20.42-24.37 ms against 20.8, 16-17 dropped of 552; own frame cost p50 0.21 / p99 4.2 ms | not measured on a real display (cage has no vsync) |
| 004 | met on fixtures (exact); live check within tolerance | `history-vs-proc.sh` |
| 005 | fixtures exact; live cgtop compare passes 3 of 9 runs on unit CPU (host load swings) | see the cgtop sections; authoritative test `live_unit_cpu_matches_cgroup_counters` passes |
| 006 | headless half met (reference diff in tests); the real-session screenshot half is NOT done (QA-019) | |
| 007 | met in kitty, ghostty, foot (sixel) | `scripts/term-matrix.md`; SSH, Termius, tmux window switching not verified |
| 008 | met | QA-018 above |
| 009 | met | parity test |
| 010 | NOT measured | no start-up timing was taken |
| 011 | met | action tests |

### INFRA-008 / TC-035: gates

Dev shell, final source (host load 10.85, CPU pressure avg10 13.09): `cargo fmt --check` rc=0; `cargo clippy
--workspace --all-targets -- -D warnings` rc=0; `scripts/check-lines.sh` "every .rs file is at most 200 lines";
`cargo test --workspace`: 474 passed, 0 failed, 1 ignored (the release-only scan budget). The first run of the gate found
and fixed: clippy `manual_inspect` in `pulse-tui/src/app/mod.rs`, and two files over 200 lines (that file, split into
`app/report.rs`; `pulse-gui/src/procs/tests_rig.rs`, one alias removed). Pure refactors; the release binary was rebuilt
and the tui walk re-run on it.

`nix build .#pulse .#pulse-tui` first failed in the build sandbox four times, each a difference from the dev shell, fixed
in `flake.nix` only: (1) the live-readings test calls `free` (added `procps` to `nativeCheckInputs`); (2) the offscreen
render tests found no Vulkan adapter (`VK_DRIVER_FILES` and `LD_LIBRARY_PATH` in `preCheck`); (3) three tests were skipped
in the package checks: `live_unit_cpu_matches_cgroup_counters` (needs more than ten cgroups with a cpu.stat, the sandbox
has fewer), `pid_1_and_a_root_owned_process_are_refused_with_their_reasons` (needs a second root-owned process) and
`geometry_budget_300_samples_at_600_px` (a wall-clock budget; it failed at load 40). All three pass in the dev shell. (4)
`--no-fail-fast`, so one run lists every failing target. Last run: both packages built, rc=0, 19 m 35 s, load 34.6 at the
start and 23.0 at the end (`nice -n 10`); pulse package 472 tests passed, pulse-tui package 305 passed, 0 failed. Both
`bin/pulse --help` print the usage and `pulse tui` with no terminal exits 2.

The manual matrix (kitty, ghostty, foot, tmux, scale, instances, keyboard walk) is the evidence of QA-013, QA-014, QA-016, QA-017, QA-020,
QA-021 and `scripts/term-matrix.md`; it was not re-run in full in Phase 12 beyond QA-020 and QA-021. Not run: the real
session (QA-019); a start-up time measurement (SC-010); foot idle CPU (SC-002).
