# Idea: Expanded detail rows for Battery and GPU cards

Status: idea capture.

## Problem

In `crates/pulse-scene/src/cards/mod.rs`, expanding a card builds detail rows for `Cpu`, `Memory`, `Disk`, `Network`, `Temperature`, and `Why`, while `Battery` and `Gpu` fall through to `_ => Vec::new()`. Expanding either card shows no additional detail.

## Goal

Bring `Battery` and `Gpu` cards to parity with the other metric cards by showing calm, read-only detail rows when expanded.

## Scope

- **Battery detail rows** (from existing `/sys/class/power_supply/*` readings where exposed):
  - Status (`charging`, `discharging`, `full`, `not charging`)
  - Power draw / charge rate (W)
  - Estimated time remaining (when discharging/charging with a valid rate)
  - Health / capacity (`energy_full` vs. `energy_full_design`, or `charge_*` equivalent)
  - Cycle count (when exposed)
- **GPU detail rows** (from unprivileged `/sys/class/drm` readings for `i915`, `xe`, `amdgpu` where exposed):
  - Driver / device name
  - Current vs. max clock frequency
  - VRAM used / total (when exposed)
  - Engine busy percentage (when exposed)
- Gracefully omit any row whose sysfs file is absent or unreadable; never panic or display placeholder zeros.
- Add rows only in `pulse-scene` (`crates/pulse-scene/src/detail.rs` or a sibling helper) so both GUI and TUI render them identically.
- Extend `parity.rs` and fixture tests to cover both cards with complete and partial sysfs data.

## Constraints

- No root, no privileged helpers, no NVIDIA proprietary tooling (unchanged CT-001 rule).
- Idle cost with cards folded must remain unaffected (read extra fields only when expanded if they add measurable I/O).
- Keep the calm tone and single value formatter in `pulse-scene/src/format.rs`.
