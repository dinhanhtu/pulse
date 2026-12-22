# Contract amendments (APPLIED 2026-12-22, authorised by the user; task PLS-WHY-DOC-001)

**Status**: Applied and re-frozen: CT-001 1.5, CT-002 1.4, CT-004 1.2 (changelog rows in the 001 contract files; ADR-009, ADR-010). Original proposal text follows.

(Original status: Proposed.) CT-001 to CT-005 are Frozen and have not been touched by this feature's spec phase. Each change below needs the user's authorisation; task PLS-WHY-DOC-001 applies them and re-freezes (as ADR-003, ADR-006 and ADR-008 did for earlier versions). All three are additive: no existing field, signature or exit code changes meaning, so existing tests must pass unchanged.

| # | Contract | From to | Change | Needed by | Breaking? |
|---|---|---|---|---|---|
| A1 | PLS-MON-CT-001 (Sampler and Snapshot) | 1.4 to 1.5 | `VisibleSet` gains `why_slow: bool` (default false). `Snapshot` gains `diag: Option<Arc<Diagnosis>>`, `Some` only while `why_slow`, held (same `Arc`) between diagnostic cycles like `procs` (1.4). Cadence rule: one diagnostic cycle every `ceil(2 s / interval)` cycles. Read set grows by the files in CT-006. `Sampler::sample` and its cycle budget without the card are unchanged. | FR-002, FR-003, FR-024 | no (additive field; struct literals in tests need `..Default`) |
| A2 | PLS-MON-CT-002 (Scene and render model) | 1.3 to 1.4 | `CardId::Why` (serde `"why"`); `pulse-scene::why` with `WhyModel`, `why_model()`; `visible_set` sets `why_slow` for an expanded Why card; new severity tokens `Warn`, `Crit` in both themes with a 3:1 contrast test. | FR-001, FR-027 | no (older binaries read a `ui.toml` with `"why"` as corrupt and ignore it) |
| A3 | PLS-MON-CT-004 (command line) | 1.1 to 1.2 | New subcommand `pulse explain` and exit codes 5, 6, 7, 8, 9 (defined in PLS-WHY-CT-007). Wording of "stdout is used only by `--version`/`--help` and the terminal UI" extends to `explain`. "No files other than `ui.toml`" is read as "no file *written* other than `ui.toml`": `explain` reads `explain.toml` and never writes. | FR-028, FR-039 | no |

Not affected: PLS-MON-CT-003 (actions; explain performs none) and PLS-MON-CT-005 (terminal graphics).

New contracts (also Proposed, in `contracts/`): PLS-WHY-CT-006 (diagnosis API and rules) and PLS-WHY-CT-007 (`pulse explain`). They do not alter CT-001..005 until A1 to A3 are authorised.

Also for the user (not a contract): the constitution says "no files written outside its own state directory". `explain` writes nothing, so it complies; it does read a config file under `$XDG_CONFIG_HOME`, which the constitution does not forbid but never mentioned.
