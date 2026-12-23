# Idea: Calibrate "Why slow?" thresholds (per-core interrupt rates)

Status: idea capture.

## Problem

In `crates/pulse-core/src/diag/rules/table.rs`, `IRQ_SOURCE_PER_S = 20_000.0` is a flat host-wide threshold. During live QA on a 16-core laptop (`docs/output/qa006-tui-3-restart.png`), normal local timer interrupts (`LOC`) hit `20,160/s` (`30,538/s` total) and tripped a false-positive `Note: interrupts — Hardware is interrupting the CPU very often.` finding.

The comment at the top of `table.rs` already notes that all values are `[INFERENCE]` first guesses not tuned on real incidents.

## Goal

Eliminate false-positive `Why slow?` findings on healthy multi-core machines while keeping genuine storms and contention visible.

## Scope

- Scale per-core interrupt sources (such as `LOC` and `RES` / timer interrupts) by logical CPU count instead of comparing the host total against a flat `20,000/s` threshold.
- Review whether `IRQ_TOTAL_PER_S` and `SOFTIRQ_PER_S` should likewise scale with core count or have separate per-core vs. single-IRQ-line thresholds.
- Audit the remaining `table.rs` constants (`CPU_PSI`, `MEM_PSI`, `IO_PSI`, `DISK_AWAIT_MS`, `QUEUE_SHARE`, `BUSY_PCT`) during a real-session idle + load check (`PLS-WHY-QA-015`).
- Keep all thresholds in the single `crates/pulse-core/src/diag/rules/table.rs` module and update fixture/unit tests for both low-core and high-core counts.

## Constraints

- No change to `pulse-core` read-only, unprivileged sampling contract (CT-001 / CT-006).
- Any threshold change must preserve parity between window and terminal front ends (both read `WhyModel` from `pulse-scene`).
- Document the rationale for each changed threshold directly in `table.rs` and `PLS-WHY-QA-015` observations.
