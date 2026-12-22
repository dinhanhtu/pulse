# Contract: PLS-MON-CT-004 — `pulse` command line and exit codes

**Contract ID**: `PLS-MON-CT-004`
**Type**: CLI command
**Version**: 1.2 (2026-12-22)
**Status**: Frozen (re-frozen at 1.2 by ADR-010, authorised by the user 2026-12-22; re-frozen at 1.1 by ADR-003; 1.0 was frozen by PLS-MON-DOC-001)
**Maps to**: FR(s) `[PLS-MON-FR-023, PLS-MON-FR-025, PLS-MON-FR-029, PLS-MON-FR-030, PLS-MON-FR-034, PLS-MON-FR-037]` · User story `[US5, US6, US8]`

## Operation

- **Summary**: One binary. `pulse` opens the window; `pulse tui` runs the terminal front end.
- **Signature**:
  ```text
  pulse [--theme dark|light] [--interval SECS] [--read-only] [--no-state] [--reduce-motion] [--debug]
  pulse tui [same flags] [--graphics kitty|sixel]
  pulse explain [explain flags: PLS-WHY-CT-007]     // only in a build with the Cargo feature `explain` (non-default)
  pulse --version | --help
  ```
- **Auth**: none.

## Request

| Flag | Type | Default | Notes |
|---|---|---|---|
| `--theme` | `dark|light` | saved state, else dark | |
| `--interval` | seconds | 1 | 0.5 to 5 |
| `--read-only` | bool | false | removes every action entry point (FR-023) |
| `--no-state` | bool | false | no read, no write of `ui.toml` |
| `--reduce-motion` | bool | false | window: expand/collapse is instant |
| `--graphics` | `kitty|sixel` | auto-detect | `tui` only; skips detection of the other protocol |
| `--debug` | bool | false | diagnostics to stderr only |

## Response (exit codes)

| Code | Meaning | stdout / stderr |
|---|---|---|
| 0 | normal quit | terminal restored |
| 1 | internal error | message on stderr |
| 2 | `pulse tui` with stdout not a tty | one line on stderr; no escape sequences on stdout |
| 3 | `pulse tui` and no usable graphics protocol, or tmux passthrough off | multi-line message on stderr naming protocols tried, likely cause (SSH, Termius, Linux console, tmux) and the fix; nothing drawn |
| 4 | `pulse` (window) could not create a window or GPU device | message on stderr naming the missing library or device; suggests `pulse tui` |
| 5 to 9 | `pulse explain` only: no runtime, no model, runtime failed, timeout, empty output | defined by `PLS-WHY-CT-007`; the window and `tui` never use them |
| 64 | usage error (bad flag value) | usage on stderr |

**Errors**: all failures print to stderr; stdout is used only by `--version`/`--help`, by the terminal UI and by `pulse explain` (its report). In a build without the `explain` feature the word `explain` is an ordinary usage error (exit 64).

## Load & Limits

- Detection query timeout 500 ms; startup to first frame <= 500 ms (A) / first image <= 300 ms (B) after detection.
- No network. No file is written other than `ui.toml` (FR-036); `pulse explain` reads `explain.toml` and writes nothing (1.2).

## Changelog

| Version | Date | Change | Why / evidence |
|---|---|---|---|
| 1.2 | 2026-12-22 | Subcommand `pulse explain` and exit codes 5 to 9 (defined in `PLS-WHY-CT-007`), compiled only with the non-default Cargo feature `explain`; stdout also carries the explain report; "no files other than `ui.toml`" is read as no file written other than `ui.toml`, so explain may read `explain.toml` | ADR-010; feature 002, authorised by the user 2026-12-22 (task PLS-WHY-DOC-001); implemented in phase 8 of feature 002, not yet in this build |
| 1.1 | 2026-12-21 | Usage errors (bad value, unknown flag) exit 64 and always end with a `Usage:` line on stderr (clap exits 2 by default and omits the line for bad values); no other change | Phase 2: `crates/pulse/tests/ct004.rs` (TC-029) |
| 1.0 | 2026-12-21 | First frozen version | PLS-MON-DOC-001 |
