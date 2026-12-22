# SA Review — 002-why-slow

- **Date**: 2026-12-22
- **Reviewer**: SA Gate (automated)
- **Status**: PASS WITH WARNINGS

Scope: extension of the existing 001 workspace. Baseline: `specs/001-pulse/architecture.json` plus the current crate graph. `architecture.json` here shows only the new and changed elements.

## Architecture Alignment

### Layer Boundaries
No violations found. `pulse-core::diag` imports no toolkit, terminal, model or network crate; `pulse-scene::why` imports only `pulse-core`; `pulse-explain` imports only `pulse-core` and std-class crates. The rule that matters most (CA-1): `pulse-gui` and `pulse-tui` must not depend on `pulse-explain` (checked by `cargo tree` in a task). The engine takes samples and returns findings with no I/O, so the sampler thread is the only place that touches files.

### Coupling
- COUPLING: `pulse-explain` -> `pulse-core` (`Diagnosis`, `Finding`, `Sampler` for the short window) [acceptable: reads typed data through CT-006 only; it never reads card text]
- COUPLING: `pulse-scene::why` -> `pulse-core::diag` types [acceptable: same direction as every other card]
- COUPLING: `pulse` bin -> `pulse-explain` [acceptable: one dispatch call; `--no-default-features` and a possible Cargo feature keep it optional]
- No God Object risk: the plan splits readers, rules and hysteresis into files of at most 200 lines. Two existing files are near the limit (`cards/mod.rs` 185, `theme.rs` 184) and are split first.

### Architecture Fit
All new containers and components appear in `architecture.json` (`explain`, `cfg`, `diag`, `why`, `scrub`, `runner`; extended `sampler`). One new container, `pulse-explain`, is justified in Complexity Tracking. A new external, "Local model runtime", is a boundary the user controls and installs; pulse never bundles or downloads it.

### Pattern Consistency
Patterns follow the codebase: immutable `Arc` hand-off held between cycles like `procs`; a card body model like `procrows`; injectable roots for fixtures like `SamplerConfig`; unavailable-as-data like the existing gpu and battery readers. New: a `Spawner` test double (needed for the failure matrix) and sample-counted state machines.

## NFR Coverage

| Category | Status | Notes |
|---|---|---|
| Performance | PARTIAL | Folded idle: covered (zero reads, counter test, regression run). Card-open cost: covered by design (cadence, reuse, slow thread) but UNMEASURED; the spike and SC-002 measure it; ADR-011 only if over 1.0 %. Not pre-approved. |
| Scalability | COVERED | descent bounded (40 reads, depth 6, 32 pids); interrupt sources capped at 64; findings capped at 8; tested with a many-cgroup fixture |
| Security | COVERED | no privilege, no setuid, no helper; no `unsafe`; explain: no shell, argv only, closed scrubber type, hostile-output sanitiser, no network code. The runtime's own behaviour is the user's responsibility (stated). |
| Reliability | COVERED | every source has an unavailable path, no panic on any input; vanishing cgroups and pids skipped; runner kills and reaps on timeout and memory breach; failure matrix. Known limits stated: soft memory cap, orphan on SIGTERM to pulse alone. |
| Maintainability | COVERED | files <= 200 lines, one rule per file, thresholds in one table, no new dependency |
| Data integrity | COVERED | counter-went-backwards skips a rate; calm never shown when a required source is missing; evidence refresh separate from state changes |
| Observability | PARTIAL | `--debug` stderr line per diagnostic cycle cost and slow-thread use; explain prints stage and reason on stderr. No telemetry by design. |
| Privacy | COVERED | allow-list scrubber by construction plus property test; prompt shown before send on a tty; no write outside `ui.toml`; `explain.toml` is read-only |

## Issues

### Blocking (must fix before tasks)
None.

### Warnings (fix before implement)
1. The three contract amendments (CT-001 1.5, CT-002 1.4, CT-004 1.2) and the two new contracts are Proposed. Implementation tasks that depend on them are blocked behind PLS-WHY-DOC-001 (the user authorises and freezes).
2. The card-open idle cost is unknown. If the card alone exceeds 1.0 %, ADR-011 is needed and the user must approve an exception; the plan does not assume one.
3. Thresholds are defaults `[INFERENCE]`, not validated on real incidents; real-session look (QA task) belongs to the user.
4. The ollama adapter cannot give the same guarantees as `llama-cli` (daemon, loopback socket in the runtime, uncapped model memory). User decision pending (question 3 in the final report).
5. The shared requirements inventory makes the all-REQs `em check req-coverage` flag other features' REQs in the real tree; each feature passes in a scratch root. Needs an em change or an inventory split (outside this repo).

## ADR
No ADR file written this turn (implementation phase). Proposed: ADR-009 (diagnostic architecture and sampling cost), ADR-010 (explain integration: shell out), ADR-011 (conditional exception). Texts are in `plan.md`; tasks write them.
