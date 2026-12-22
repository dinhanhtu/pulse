# Test Case Coverage Matrix — 002-why-slow

Generated: 2026-12-22

## FR Coverage

| FR ID | Description (short) | Covered by | Status |
|-------|--------------------|-----------:|--------|
| PLS-WHY-FR-001 | [REQ-034]: A card "Why slow?" exists in both front ends, folded by de… | TC-001, TC-025, TC-026 | ✅ |
| PLS-WHY-FR-002 | [REQ-048]: The folded card shows fixed text and reads no diagnostic s… | TC-002 | ✅ |
| PLS-WHY-FR-003 | [REQ-048]: Opening the card turns diagnostic sampling on; folding it… | TC-002, TC-003, TC-026 | ✅ |
| PLS-WHY-FR-004 | [REQ-035, REQ-043]: Only these are read: /proc/pressure/*, /proc/vmst… | TC-004, TC-014 | ✅ |
| PLS-WHY-FR-005 | [REQ-036]: System pressure for cpu, memory and io is read from /proc/… | TC-006 | ✅ |
| PLS-WHY-FR-006 | [REQ-036, REQ-045]: The responsible cgroup is found by descent from t… | TC-015, TC-016 | ✅ |
| PLS-WHY-FR-007 | [REQ-036, REQ-045]: For a named cgroup the top process is named from… | TC-016 | ✅ |
| PLS-WHY-FR-008 | [REQ-037]: CPU rules: CPU pressure finding (warning at some avg10 >=… | TC-001, TC-005, TC-009 | ✅ |
| PLS-WHY-FR-009 | [REQ-038]: Interrupt rules: per-source and total rates from two reads… | TC-010 | ✅ |
| PLS-WHY-FR-010 | [REQ-039]: Memory rules: memory pressure finding (warning >= 10, crit… | TC-007 | ✅ |
| PLS-WHY-FR-011 | [REQ-040]: Disk rules per block device: in-flight requests, average w… | TC-008 | ✅ |
| PLS-WHY-FR-012 | [REQ-036, REQ-040]: IO pressure finding (warning >= 10, critical >= 3… | TC-008 | ✅ |
| PLS-WHY-FR-013 | [REQ-041]: GPU: gpu_busy_percent (amdgpu) at or above 95 % over the w… | TC-011 | ✅ |
| PLS-WHY-FR-014 | [REQ-042]: The driver list (name, version where /sys/module/<m>/versi… | TC-012 | ✅ |
| PLS-WHY-FR-015 | [REQ-043]: A source that is absent, unreadable or malformed is marked… | TC-013, TC-023 | ✅ |
| PLS-WHY-FR-016 | [REQ-044]: The engine is a pure function of its inputs (Diagnoser::pu… | TC-024 | ✅ |
| PLS-WHY-FR-017 | [REQ-045]: A finding has a kind, a severity (info, warning, critical)… | TC-001, TC-021 | ✅ |
| PLS-WHY-FR-018 | [REQ-045, REQ-046]: Findings are ordered by severity, then a fixed ru… | TC-020, TC-021 | ✅ |
| PLS-WHY-FR-019 | [REQ-045]: The open card shows at most 3 findings without scrolling a… | TC-001, TC-020, TC-021 | ✅ |
| PLS-WHY-FR-020 | [REQ-046]: Hysteresis, counted in diagnostic samples: a finding is ra… | TC-005, TC-017, TC-020, TC-022 | ✅ |
| PLS-WHY-FR-021 | [REQ-046, REQ-047]: With fewer than 2 samples the card says it is che… | TC-003, TC-019 | ✅ |
| PLS-WHY-FR-022 | [REQ-047]: With the engine ready, all required sources readable and n… | TC-018 | ✅ |
| PLS-WHY-FR-023 | [REQ-043, REQ-047]: If a source needed by a rule is unavailable the c… | TC-013 | ✅ |
| PLS-WHY-FR-024 | [REQ-048, REQ-049]: Diagnostic sampling runs in the sampler on every… | TC-022, TC-028 | ✅ |
| PLS-WHY-FR-025 | [REQ-048, REQ-066]: With all cards folded the idle limit of 1.0 % hol… | TC-002, TC-027 | ✅ |
| PLS-WHY-FR-026 | [REQ-049, REQ-066]: The card-open cost is measured in both front ends… | TC-028 | ✅ |
| PLS-WHY-FR-027 | [REQ-034, REQ-064]: Both front ends draw the same WhyModel from pulse… | TC-025 | ✅ |
| PLS-WHY-FR-028 | [REQ-050]: pulse explain [--window SECS] [--show-prompt] [--dry-run]… | TC-029, TC-030, TC-034 | ✅ |
| PLS-WHY-FR-029 | [REQ-050, REQ-060]: Neither front end starts explain; pulse-gui and p… | TC-038 | ✅ |
| PLS-WHY-FR-030 | [REQ-051, REQ-065]: The prompt is built from a closed typed schema (f… | TC-032 | ✅ |
| PLS-WHY-FR-031 | [REQ-051]: Responsible units are reduced to a class from the shape of… | TC-032 | ✅ |
| PLS-WHY-FR-032 | [REQ-057]: The prompt is the fixed template explain-v1 (at most 2 KiB… | TC-032, TC-033 | ✅ |
| PLS-WHY-FR-033 | [REQ-058]: On a terminal, the prompt is printed and a yes/no is asked… | TC-030, TC-031 | ✅ |
| PLS-WHY-FR-034 | [REQ-054]: The config is $XDG_CONFIG_HOME/pulse/explain.toml (or --co… | TC-029, TC-034 | ✅ |
| PLS-WHY-FR-035 | [REQ-052, REQ-053]: Runtime presets: llama-cli (recommended: one-shot… | TC-029, TC-034, TC-043 | ✅ |
| PLS-WHY-FR-036 | [REQ-053, REQ-061]: pulse-explain has no socket code and no network o… | TC-039 | ✅ |
| PLS-WHY-FR-037 | [REQ-055]: Limits: timeout default 120 s (5 to 600) and memory cap de… | TC-035, TC-036 | ✅ |
| PLS-WHY-FR-038 | [REQ-055]: Spawn and kill: the child is spawned directly (no shell),… | TC-035, TC-037 | ✅ |
| PLS-WHY-FR-039 | [REQ-056]: Exit codes: 0 done (or dry run), 5 no runtime (not configu… | TC-035 | ✅ |
| PLS-WHY-FR-040 | [REQ-057, REQ-062]: Output: the rules findings first (from the rules,… | TC-029, TC-036, TC-040 | ✅ |
| PLS-WHY-FR-041 | [REQ-062]: No accuracy claim for the model text appears in the README… | TC-040 | ✅ |
| PLS-WHY-FR-042 | [REQ-060, REQ-066]: Explain adds nothing to the window or terminal id… | TC-038 | ✅ |
| PLS-WHY-FR-043 | [REQ-059]: Tests need no model: a fake-runtime script covers no runti… | TC-043 | ✅ |
| PLS-WHY-FR-044 | [REQ-061]: No code in this feature changes system state (no kill, ren… | TC-004, TC-014, TC-039 | ✅ |
| PLS-WHY-FR-045 | [REQ-055]: Optional (P3, user confirms): hard_cap = "auto" runs the r… | TC-041, TC-042 | ✅ |
| PLS-WHY-FR-046 | [REQ-063]: Each finding type has a fixture test that raises it and on… | TC-005, TC-007, TC-008, TC-009, TC-010, TC-045 | ✅ |
| PLS-WHY-FR-047 | [REQ-067]: README sections: the card, setting up explain, privacy of… | TC-044 | ✅ |
| PLS-WHY-FR-048 | [REQ-068]: CT-001 to CT-005 are changed only after the user authorise… | TC-044 | ✅ |
| PLS-WHY-FR-049 | [REQ-069]: Every source file is at most 200 lines, tests are written… | TC-044 | ✅ |
| PLS-WHY-FR-050 | [REQ-070]: Fixtures and docs use generic names only; scripts/privacy-… | TC-039, TC-045 | ✅ |

## User Story Coverage

| US | Test cases | Status |
|----|-----------|--------|
| US1 Open the card and see why it is slow | TC-001 | ✅ |
| US2 A calm "nothing is wrong" and no flicker | TC-018, TC-019, TC-020 | ✅ |
| US3 Name the cgroup, unit or process responsible | TC-016, TC-017 | ✅ |
| US4 Works without privilege and with missing sources | TC-013, TC-014 | ✅ |
| US5 The same card in the window and in the terminal | TC-025, TC-026 | ✅ |
| US6 Folded costs nothing, open cost is measured | TC-026, TC-027, TC-028 | ✅ |
| US7 Hardware and driver causes | TC-009, TC-010, TC-011, TC-012 | ✅ |
| US8 Ask a small local model to explain | TC-029, TC-030, TC-038, TC-043 | ✅ |
| US9 Explain is private and shows what it sends | TC-031, TC-032, TC-039 | ✅ |
| US10 Explain fails safely | TC-035, TC-037 | ✅ |
| US11 Optional hard memory cap | TC-041, TC-042 | ✅ |

## Edge Case Coverage

| Edge case | Test case | Status |
|-----------|-----------|--------|
| EC1 **EC1**: Kernel without PSI (`/proc/pressure` absent or `psi=0`): PSI… | TC-013 | ✅ |
| EC2 **EC2**: cgroup v1 or hybrid: per-cgroup PSI unavailable, system PSI… | TC-015 | ✅ |
| EC3 **EC3**: A file exists but is unreadable (permission): unavailable, n… | TC-006, TC-013 | ✅ |
| EC4 **EC4**: A counter goes backwards (swapoff, device reset, hot-unplug)… | TC-023 | ✅ |
| EC5 **EC5**: A cgroup, device or pid vanishes between listing and reading… | TC-016 | ✅ |
| EC6 **EC6**: Thousands of cgroups: the descent reads at most 40 pressure… | TC-015 | ✅ |
| EC7 **EC7**: Container or VM with no thermal, cpufreq or drm data: those… | TC-013 | ✅ |
| EC8 **EC8**: NVIDIA or any unknown GPU driver: no GPU rows, not an error. | TC-011 | ✅ |
| EC9 **EC9**: Window hidden or occluded with the card open: sampling stops… | TC-003 | ✅ |
| EC10 **EC10**: Sampling interval 5 s: one diagnostic sample per cycle; hys… | TC-022 | ✅ |
| EC11 **EC11**: Explain with hostile unit or device names (newline, control… | TC-032 | ✅ |
| EC12 **EC12**: The model prints escape sequences, a very long answer, or o… | TC-036 | ✅ |
| EC13 **EC13**: Explain with PSI unavailable: the prompt says which data wa… | TC-033 | ✅ |
| EC14 **EC14**: Explain run with no terminal and no `--yes`: it runs withou… | TC-031 | ✅ |
| EC15 **EC15**: Ctrl-C during explain: the child is in the same process gro… | TC-037 | ✅ |

## Summary
- FRs covered: 50 / 50
- User stories covered: 11 / 11
- Edge cases covered: 15 / 15
- ❌ Missing coverage: none
