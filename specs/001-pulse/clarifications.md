# Clarifications — pulse

**Status:** NO BLOCKERS — 14 items, none stops the spec. Each carries the default the spec adopts. The five marked **confirm** are choices the user may want to override; nothing in the plan is irreversible.
**Generated:** 2026-12-21
**Sources reviewed:** docs/input/pulse.md (all of it)

The brief authorised reasonable defaults ("make reasonable defaults and list them under assumptions"), so items are recorded as ✅ with the adopted default and the reason. Only the user can turn a ✅ into a ❌.

---

## B — Ambiguous Requirements

| # | Source | The text says | Interpretations | Adopted default | Status |
|---|--------|---------------|-----------------|-----------------|--------|
| B-1 | pulse.md:41 | "stays near 0-1% CPU when idle" | idle = window hidden, or visible with no input? | Idle = visible, no input, steady 1 Hz sampling, all cards collapsed, measured over 60 s: <= 1.0% of one core on this machine. Hidden/occluded window: 0 redraws, sampling paused or reduced. | ✅ |
| B-2 | pulse.md:67 | "correct against /proc numbers within a stated tolerance" | tolerance not stated | CPU % within 1 percentage point, memory and disk bytes within 1%, network rate within 5% (rate windows differ by timing jitter), against an independent reading taken over the same interval. | ✅ |
| B-3 | pulse.md:68 | "matches systemd-cgls / systemd-cgtop for the same moment" | exact equality is impossible between two reads | Same set of units and same pid membership per unit when the system is quiescent (a fixture comparison is exact; live comparison allows processes that spawn or exit between reads); unit CPU % within 2 percentage points + 1% of the unit's value of the kernel `cpu.stat` counters read at the same instant (`crates/pulse-core/tests/live_units.rs`); the `systemd-cgtop` cross-check (`scripts/cgtop-compare.sh`, same tolerance) is a manual QA task on a quiet host, because two tools never sample the same window. | ✅ |
| B-4 | pulse.md:66 | "60 fps without frame drops" | measured how? at which refresh rate? | On this machine's display: frame time p99 <= 1.25 x the display frame interval during a 300 ms expand/collapse, <= 1 dropped frame in 20 consecutive toggles. At a 60 Hz display this is 16.7 ms. | ✅ |

## C — Architecture Decisions

| # | Decision | Recommendation | Status |
|---|----------|----------------|--------|
| C-1 | **confirm** Process actions on by default behind a confirmation, or opt-in? ("read-only by default", pulse.md:50) | Monitoring is read-only; the process panel offers an action menu on the selected row, every action asks for confirmation naming pid, command and signal. `--read-only` removes the actions. Reason: htop users expect kill; the confirmation makes it never silent. | ✅ |
| C-2 | **confirm** Persist fold state and theme? | Yes: one small file `$XDG_STATE_HOME/pulse/ui.toml` (the only file pulse writes). `--no-state` disables it. | ✅ |
| C-3 | **confirm** Does B animate expand/collapse? | No. Terminal layout is cell-granular; a collapse reflows in one frame. The window front end animates. | ✅ |
| C-4 | **confirm** Group-level actions (signal a whole unit)? | Not in v1. Actions are per process only. | ✅ |
| C-5 | Network source: /proc/net/dev or netlink? | `/proc/net/dev` plus `/sys/class/net/*/{operstate,speed}`. Netlink adds a dependency for no v1 gain. | ✅ |
| C-6 | Process and unit CPU: from per-process stat or from cgroup `cpu.stat`? | Groups use cgroup `cpu.stat`/`memory.current` (same source as `systemd-cgtop`, includes exited children); process rows use `/proc/<pid>/stat`. | ✅ |

## D — Solution / Technology Decisions

| # | Decision | Recommendation | Status |
|---|----------|----------------|--------|
| D-1 | Toolkit for A: egui or iced | Plan decides (research.md). Recommended: egui/eframe on wgpu. | ✅ (decided in plan) |
| D-2 | One binary or two | Plan decides. Recommended: one `pulse` binary, `pulse tui` subcommand, Cargo features `gui` and `tui` so a terminal-only build exists. | ✅ (decided in plan) |
| D-3 | **confirm** No image support in B: message or plain text fallback | Message and non-zero exit; no character graphs (the brief prefers the message). | ✅ |

## E — Other

| # | Question | Adopted default | Status |
|---|----------|-----------------|--------|
| E-1 | GPU card on this Intel laptop? | Show a GPU card only when a utilisation counter is readable without privileges (amdgpu `gpu_busy_percent`). On this host (Intel, card1) it is hidden. Temperature and battery cards appear because hwmon and `BAT0` exist. | ✅ |
