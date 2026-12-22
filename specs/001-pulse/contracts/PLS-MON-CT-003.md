# Contract: PLS-MON-CT-003 — Process action API (core, confirm-gated)

**Contract ID**: `PLS-MON-CT-003`
**Type**: Rust crate API (library boundary `pulse-core::actions`)
**Version**: 1.1 (2026-12-21)
**Status**: Frozen (re-frozen at 1.1 by ADR-003; 1.0 was frozen by PLS-MON-DOC-001)
**Maps to**: FR(s) `[PLS-MON-FR-020, PLS-MON-FR-021, PLS-MON-FR-022, PLS-MON-FR-023]` · User story `[US4, US6]`

## Operation

- **Summary**: A two-step API: `request()` validates and returns a `Pending` describing exactly what will happen; only `confirm(token)` performs the system call. There is no one-step action.
- **Signature**:
  ```text
  Actions::new(read_only: bool, self_pid: u32, uid: u32) -> Actions
  Actions::request(&mut self, kind: ActionKind, target: &ProcessEntry) -> Result<Pending, Reason>
  Actions::confirm(&mut self, token: u64) -> ActionOutcome         // re-verifies identity, then pidfd_open + pidfd_send_signal, or setpriority
  Actions::cancel(&mut self, token: u64)
  Pending::describe(&self) -> String                               // pid, command, owner, action: the text the front end must show
  ```
- **Auth**: the running user only; no sudo, polkit or capability use.

## Request / Response

| Input | Constraint |
|---|---|
| `kind` | `Signal(Term|Kill|Stop|Cont)` or `Renice(n)` with `n > current nice` and `n <= 19` |
| `target.uid` | equals the current uid |
| `target.pid` | not 1, not `self_pid` |

**Success**: `request` -> `Pending`; `confirm` -> `Done`.

**Errors** (`Reason` / `ActionOutcome`):

| Code | When |
|---|---|
| `ReadOnly` | built with `--read-only` (request refuses; no UI exists either) |
| `NotOwner` | target uid differs from the current uid |
| `IsInit` / `IsSelf` | pid 1 or pulse's own pid |
| `WouldRaisePriority` | requested nice is lower than or equal to the current nice (privilege needed) |
| `IdentityChanged` | at confirm time the pid's start time differs from `target.start_ticks` |
| `Gone` | the process exited (`ESRCH` / pidfd_open `ESRCH`) |
| `Busy` | `request()` while another `Pending` is open and not expired (EC11); the open one is unaffected |
| `Expired` | `confirm(token)` with a token that is unknown, already used, cancelled, superseded, or older than 60 s; nothing is performed |
| `Failed(errno)` | the kernel refused (for example `EPERM`) |

## Load & Limits

- One `Pending` at a time per `Actions`; a second `request()` while one is open returns `Err(Reason::Busy)` (EC11). A confirm token is single use: `confirm` spends it whatever the outcome (success, `IdentityChanged`, `Gone`, `Failed`), so a repeated confirm returns `Refused(Expired)`. A `Pending` expires after 60 s (`Refused(Expired)`; a new `request` is then accepted).
- Every outcome is returned to the caller; the front end MUST display it (never silent).

## Changelog

| Version | Date | Change | Why / evidence |
|---|---|---|---|
| 1.1 | 2026-12-21 | `Reason::Busy` and `Reason::Expired` added to the error table; confirm token is single use with a 60 s expiry; `request` reports Busy as `Err(Reason::Busy)` | Phase 2 report item 2: `crates/pulse-core/src/actions/tests.rs`, `tests/ct003.rs` (every `Reason`, one pending at a time) |
| 1.0 | 2026-12-21 | First frozen version | PLS-MON-DOC-001 |
