# SA Review — 001-pulse

- **Date**: 2026-12-21
- **Reviewer**: SA Gate (automated)
- **Status**: PASS WITH WARNINGS

Scope: greenfield; no existing codebase or C4 baseline. `architecture.json` was authored in the plan phase and is the baseline reviewed here.

## Architecture Alignment

### Layer Boundaries
No violations found. Crate graph `pulse-core` <- `pulse-scene` <- `pulse-gui`/`pulse-tui` <- `pulse` enforces the dependency rule (CA-1); a toolkit import in an inner crate does not compile. Process actions sit in core, behind the confirm-gated API, so no front end calls `kill` directly.

### Coupling
- COUPLING: `pulse-gui` -> `pulse-core` (direct, for sampler start and actions) [acceptable: through CT-001/CT-003 only; keep the use limited to those two modules]
- COUPLING: `pulse-tui` -> `pulse-core` [same]
- No God Object risk: `pulse-scene::lib.rs` re-exports only; no single file is planned to be imported by 5+ modules except `snapshot.rs` and `fold.rs`, which are plain data types.

### Architecture Fit
Greenfield, Reuse Table is `none`. All five containers and the five core components in the plan appear in `architecture.json`. No gap.

### Pattern Consistency
APPLY rows (ring buffer, immutable snapshot, strategy, two-step command, adapter) are used once each and consistently. No AVOID row is contradicted by the planned file layout.

## NFR Coverage

| Category | Status | Notes |
|---|---|---|
| Performance | COVERED | budgets, measurement scripts per SC, spike first, mitigation ladder. Numbers are targets (`to measure`) |
| Scalability | COVERED | 3000 processes / 128 cores stated; lazy process scan; ring caps |
| Security | COVERED | read-only default sources, own-uid actions, pidfd identity check, no network, strace check |
| Reliability | COVERED | absent sources degrade to absent data; terminal restore on every exit path; corrupt state ignored |
| Maintainability | COVERED | 200-line files, crate boundaries, contract tests |
| Data integrity | COVERED | measured dt rates, counter-reset handling, atomic state write |
| Observability | PARTIAL | `--debug` and frame stats exist, but log format and the amount of diagnostics are not specified |
| Accessibility | PARTIAL | contrast test and `--reduce-motion` planned; keyboard-only operation of A is in the spec but has no dedicated check |

## Issues

### Blocking (must fix before tasks)
None.

### Warnings (fix before implement)
1. R1 (idle cost with slide animation) is the single large risk; INFRA-005 must run before any chart work in A. If it fails at every ladder step, the spec's rollback criterion applies and the user decides.
2. Foot and wezterm are not available on the build host; sixel (foot) cannot be verified by the agent. The user must provide them or accept a manual check.
3. tmux passthrough and sixel in tmux are not verified; treat as unknown until INFRA-006.
4. Observability and accessibility rows above need one task each (debug output format; keyboard navigation check).
5. Dependency versions come from crates.io lookups during research; they are pinned only when `Cargo.lock` exists.

## ADR
ADR-001 (toolkit and render stack, new dependencies) and ADR-002 (no graphics fallback) created at `docs/decisions/`.
