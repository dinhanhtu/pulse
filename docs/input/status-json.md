# Idea: Scriptable one-shot status and diagnosis output (`pulse status --json`)

Status: idea capture.

## Problem

`pulse` currently exposes live data only through its interactive window (`pulse`) and terminal UI (`pulse tui`), plus the optional LLM-backed `pulse explain`. There is no fast, deterministic, non-interactive way to print the current snapshot and `Why slow?` findings for shell scripts, status bars (waybar, tmux), or bug reports.

## Goal

Add a read-only, one-shot subcommand (e.g., `pulse status [--json]`) that samples once, optionally runs the `Why slow?` rules engine, prints calm plain text or stable JSON to stdout, and exits.

## Scope

- Reuse `pulse_core::Sampler` and `pulse_core::diag` directly with no UI crates initialized (no Wayland/Vulkan/crossterm startup).
- Default text output: concise summary of CPU, memory, disk, network, temperature, battery/GPU (when present), and any `Why slow?` findings.
- `--json` output: versioned, deterministic schema containing the snapshot metrics and ranked `Diagnosis` findings (same source of truth as the UI cards).
- Optional `--why` (or include findings by default with a `--no-why` flag) and `--samples N` (default 2 short samples so rate-based metrics like CPU %, disk/net rates, and IRQ rates are populated).
- Clear exit codes consistent with `PLS-MON-CT-004` (and `0` on success).
- Contract tests verifying JSON shape, absent-source handling, and no writes to `ui.toml` or any other file.

## Constraints

- Read-only and unprivileged; writes no files (`--no-state` behavior always on).
- No network access, no external runtime, no LLM invocation (distinct from `pulse explain`).
- Requires a small additive amendment to `PLS-MON-CT-004` (new subcommand) before implementation.
- Check whether `serde_json` is already in `Cargo.lock` / workspace manifest before adding any dependency.
