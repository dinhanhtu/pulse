# Test Case Coverage Matrix — 001-pulse

Generated: 2026-12-21

## FR Coverage

| FR ID | Description (short) | Covered by | Status |
|-------|--------------------|-----------:|--------|
| PLS-MON-FR-001 | [REQ-019]: The core crate MUST sample total and per-core CPU, memory… | TC-003, TC-004, TC-005, TC-008 | ✅ |
| PLS-MON-FR-002 | [REQ-010]: The core MUST sample temperature (hwmon) and battery (powe… | TC-001, TC-002, TC-006 | ✅ |
| PLS-MON-FR-003 | [REQ-019, REQ-018, REQ-028]: The core MUST keep each series in a fixe… | TC-007, TC-008 | ✅ |
| PLS-MON-FR-004 | [REQ-018]: The core MUST sample only what a front end currently shows… | TC-009, TC-014, TC-020 | ✅ |
| PLS-MON-FR-005 | [REQ-019, REQ-020]: The core MUST expose one immutable snapshot per s… | TC-003, TC-004, TC-010, TC-039 | ✅ |
| PLS-MON-FR-006 | [REQ-014, REQ-029]: The core MUST build the cgroup v2 unit tree from… | TC-017, TC-018 | ✅ |
| PLS-MON-FR-007 | [REQ-015]: The core MUST provide a flat process list with sort by CPU… | TC-019 | ✅ |
| PLS-MON-FR-008 | [REQ-020]: The core MUST hold the fold/collapse state model (which ca… | TC-011 | ✅ |
| PLS-MON-FR-009 | [REQ-002, REQ-007, REQ-008]: A toolkit-free render-model crate MUST d… | TC-027 | ✅ |
| PLS-MON-FR-010 | [REQ-011, REQ-001]: The default look MUST have no grid lines and no a… | TC-001, TC-034, TC-037, TC-038 | ✅ |
| PLS-MON-FR-011 | [REQ-017]: Chart geometry MUST support interpolation between the last… | TC-027, TC-037 | ✅ |
| PLS-MON-FR-012 | [REQ-008]: A parity check MUST fail the build when the two front ends… | TC-027 | ✅ |
| PLS-MON-FR-013 | [REQ-003, REQ-010]: A MUST show CPU, memory, disk and network cards (… | TC-001, TC-002, TC-038, TC-039 | ✅ |
| PLS-MON-FR-014 | [REQ-012]: A MUST expand and collapse a card by click and by keyboard… | TC-012 | ✅ |
| PLS-MON-FR-015 | [REQ-013, REQ-027]: A MUST animate expand/collapse (about 300 ms, eas… | TC-012, TC-013 | ✅ |
| PLS-MON-FR-016 | [REQ-017, REQ-018, REQ-026]: A MUST repaint only when a new snapshot… | TC-013, TC-014, TC-015 | ✅ |
| PLS-MON-FR-017 | [REQ-021]: A MUST run natively on Wayland (Hyprland) first and fall b… | TC-001, TC-016 | ✅ |
| PLS-MON-FR-018 | [REQ-014]: The process panel MUST show the unit/cgroup tree with each… | TC-017 | ✅ |
| PLS-MON-FR-019 | [REQ-015]: The process panel MUST offer a flat sortable mode and a se… | TC-019 | ✅ |
| PLS-MON-FR-020 | [REQ-016, REQ-023]: Process actions MUST be limited to the signals TE… | TC-021, TC-022, TC-039 | ✅ |
| PLS-MON-FR-021 | [REQ-016]: Every action MUST require an explicit confirmation naming… | TC-021 | ✅ |
| PLS-MON-FR-022 | [REQ-016, REQ-023]: Before applying a confirmed action the core MUST… | TC-023 | ✅ |
| PLS-MON-FR-023 | [REQ-023]: With --read-only no action entry point MUST exist in eithe… | TC-022 | ✅ |
| PLS-MON-FR-024 | [REQ-004]: B MUST detect terminal image support at startup by queryin… | TC-024, TC-025 | ✅ |
| PLS-MON-FR-025 | [REQ-006]: When neither protocol is available B MUST print a message… | TC-028 | ✅ |
| PLS-MON-FR-026 | [REQ-005, REQ-007]: B MUST render text (labels, numbers, process rows… | TC-024, TC-025 | ✅ |
| PLS-MON-FR-027 | [REQ-017, REQ-031]: B MUST re-send an image only when its content cha… | TC-026 | ✅ |
| PLS-MON-FR-028 | [REQ-032]: B MUST handle terminal resize (re-query cell pixel size, r… | TC-030 | ✅ |
| PLS-MON-FR-029 | [REQ-032]: When stdout is not a tty B MUST emit no escape sequences,… | TC-029 | ✅ |
| PLS-MON-FR-030 | [REQ-032]: Inside tmux B MUST either wrap graphics for passthrough (w… | TC-031 | ✅ |
| PLS-MON-FR-031 | [REQ-033]: Over a terminal that cannot show images (SSH from a phone,… | TC-028 | ✅ |
| PLS-MON-FR-032 | [REQ-012, REQ-013]: B MUST support the same fold model and keyboard o… | TC-033 | ✅ |
| PLS-MON-FR-033 | [REQ-032]: B MUST restore the terminal on every exit path (normal qui… | TC-032 | ✅ |
| PLS-MON-FR-034 | [REQ-009, REQ-024]: pulse MUST be built as one binary pulse (window b… | TC-035, TC-039 | ✅ |
| PLS-MON-FR-035 | [REQ-021, REQ-022]: The repository MUST provide a Nix flake with a de… | TC-035 | ✅ |
| PLS-MON-FR-036 | [REQ-023]: pulse MUST NOT create network sockets (AF_INET/AF_INET6),… | TC-036 | ✅ |
| PLS-MON-FR-037 | [REQ-011, REQ-012]: pulse MUST persist theme, expanded cards, folded… | TC-011, TC-034 | ✅ |
| PLS-MON-FR-038 | [REQ-030]: The project MUST include a headless render check that rend… | TC-037 | ✅ |
| PLS-MON-FR-039 | [REQ-025]: v1 MUST NOT include remote monitoring, plugin loading, Win… | TC-036 | ✅ |

## User Story Coverage

| US | Test cases | Status |
|----|-----------|--------|
| US1 Calm overview cards in the window | TC-001, TC-008, TC-039 | ✅ |
| US2 Fold and expand cards | TC-012, TC-013, TC-039 | ✅ |
| US3 Process view grouped by systemd unit | TC-017, TC-019, TC-039 | ✅ |
| US4 Kill and renice with confirmation | TC-021, TC-022, TC-039 | ✅ |
| US5 Terminal front end with pixel graphs | TC-024, TC-025, TC-028, TC-039 | ✅ |
| US6 Terminal front end: fold, processes, robustness | TC-029, TC-030, TC-031, TC-032, TC-033, TC-039 | ✅ |
| US7 Pulse stays out of the way | TC-009, TC-014, TC-015, TC-026, TC-039 | ✅ |
| US8 Themes and remembered layout | TC-034, TC-039 | ✅ |

## Edge Case Coverage

| Edge case | Test case | Status |
|-----------|-----------|--------|
| EC1 EC1 Sensor, battery or GPU absent, or a sysfs file unreadable: the ca… | TC-002 | ✅ |
| EC2 EC2 Counter wrap or reset (`/proc/stat`, `/proc/net/dev` after interf… | TC-004 | ✅ |
| EC3 EC3 Process vanishes mid-scan (`ENOENT`/`ESRCH`) or another user's `/… | TC-020 | ✅ |
| EC4 EC4 cgroup v1 or hybrid host, or the `cpu`/`memory` controller not en… | TC-018 | ✅ |
| EC5 EC5 Very many processes (>= 3000): scan stays within the CPU budget b… | TC-020 | ✅ |
| EC6 EC6 Clock jump or a long pause (suspend/resume): the sample gap is de… | TC-007 | ✅ |
| EC7 EC7 Interface appears/disappears (USB tether, VPN, docker): the inter… | TC-038 | ✅ |
| EC8 EC8 Terminal too small for the layout: B shows a one-line "terminal t… | TC-030 | ✅ |
| EC9 EC9 Display scale factor 1.0 / 1.5 / 2.0 and a monitor refresh other… | TC-013, TC-038 | ✅ |
| EC10 EC10 pulse started twice, or under a different user: independent inst… | TC-038 | ✅ |
| EC11 EC11 A user presses kill rapidly/repeatedly: one confirmation per act… | TC-023 | ✅ |
| EC12 EC12 Locale or fonts missing: the window embeds its UI font, B relies… | TC-038 | ✅ |

## Summary
- FRs covered: 39 / 39
- User stories covered: 8 / 8
- Edge cases covered: 12 / 12
- ❌ Missing coverage: none

## Notes (amendment 1.1, ADR-003)
- One tolerance for unit CPU everywhere (TC-017, SC-005, B-3): 2 percentage points + 1% of the unit's value. The automated check compares against the same-instant kernel `cpu.stat` counters (`crates/pulse-core/tests/live_units.rs`). The `systemd-cgtop` / `systemd-cgls` cross-check (`scripts/cgtop-compare.sh`) remains a manual QA task on a quiet host.

## Notes (amendment 1.2, ADR-004)
- Rates (TC-004, TC-017, TC-020) divide by the interval between the two reads of the same counter, stamped at the read (CT-001 1.2). Deterministic checks use an injected clock: `procs::cgroup` `each_group_is_timed_by_its_own_read`, `procs::scan` `..._tick_delta_over_its_own_reads`, `sampler::tests_clock`, plus the disk and net reader tests. `live_unit_cpu_matches_cgroup_counters` stays at 2 pp + 1%.
- TC-020 and FR-004: the scan budget is 20 ms CPU per 400 processes (CT-001 1.1), measured by `crates/pulse-core/tests/live_scan.rs` (release build); the 3000-process case is scaled, not yet measured.

## Notes (amendment 1.4, ADR-006)

- TC-009 and FR-004 now also cover the scan cadence: with the panel open the scan runs every `ceil(2 s / interval)`-th cycle, the cycles between repeat the same `Arc<ProcTable>`, and the cheap history gets a point every cycle (CT-001 1.4). Deterministic check with the injected clock: `sampler::tests_cadence`; the all-folded case stays in `sampler::tests` (`process_scan_runs_only_while_the_panel_is_visible`) and `tests/ct001.rs`.
- Idle CPU with the panel open (an accepted exception to the 1.0 % limit for both front ends, ADR-007; TC-014 and TC-026 are stated for the folded state) is re-measured in `measurements.md` ("Panel-open idle after the 2 s scan").

## Notes (amendment 1.3 of CT-002, ADR-005)

`format::cpu_share` is covered by `pulse-scene` `format::tests::cpu_share_is_not_clamped_and_trims_like_percent` and, in the process panel, by `pulse-gui` `procs::tests_text::the_cpu_column_shows_a_multi_core_share_unclamped`. No testcase text changed: TC-017 and the other cases never cited the clamp.

## Notes (amendment 1.2 of CT-005, ADR-008)

- TC-026 and FR-027 now also cover the chart cadence: images redraw on the first sample and then on every `ceil(2 s / interval)`-th sample, text on every sample, with an immediate redraw on resize, theme and fold change (CT-005 1.2). Deterministic check with the injected clock: `pulse-tui` `app::tests_cadence`.
- The 1.0 % idle limit for B (SC-002, TC-026) is re-measured in `measurements.md` ("Terminal front end idle after the 2 s chart cadence").
