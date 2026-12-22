---
artifact: plan
feature: 002-why-slow
feat_code: WHY
status: draft
spec_version: 4
created: 2026-12-22
updated: 2026-12-22
pipeline_version: 1.0.10
model: anthropic/claude-sonnet-5-5
---
# Implementation Plan: why slow — kernel-facts card and optional local explainer

**Branch**: `pls-why-why-slow` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/002-why-slow/spec.md`

Data model: see data-model.md

Contracts: see contracts/

Reuse Table: see the `## Reuse Table` section below (REUSE and EXTEND rows for the existing sampler, cadence, slow thread, unit labels, `CardId`, `visible_set`, `procrows` pattern, privacy and idle scripts; NEW rows justified).

## Summary

Add one card, "Why slow?", to both front ends, and one optional subcommand, `pulse explain`. The card is the product (Part 1): a pure rules engine in `pulse-core::diag` reads read-only kernel and driver files only while the card is open, produces ranked, hysteresis-stable, typed findings with the responsible cgroup and process, and a toolkit-free `WhyModel` in `pulse-scene` writes the sentences once for both front ends. Part 2 is a separate crate `pulse-explain`: it reduces the findings to a closed typed schema (no host string can be represented), renders a fixed prompt, shows it before sending on a terminal, and shells out once to a runtime the user installed (`llama-cli` recommended) under a timeout and a polled memory cap. Contract changes are proposed, not applied (`amendments-proposed.md`).

## Technical Context

**Language/Version**: Rust stable (host rustc 1.99.1), edition 2024, `unsafe_code = "forbid"` (workspace lint)

**Primary Dependencies**: none new. `rustix` (add feature `process` use for `setpriority`; already a dependency), `serde` + `toml` (explain config), `clap` (CLI), all already in the workspace.

**Storage**: none new in memory beyond one `Diagnosis` and per-rule counters; one new read-only config file `explain.toml`; `ui.toml` gains `"why"` as an expanded card id.

**Testing**: fixture roots and in-memory `DiagSample` series for every rule; a fake runtime script for explain; property test for the scrubber; parity test extension in `crates/pulse/tests/parity.rs`; live measurements with `scripts/idle-run.sh` under headless cage; `scripts/privacy-strace.sh` for sockets and writes.

**Target Platform**: Linux, procfs and sysfs; cgroup v2 and PSI optional; NixOS + Hyprland first (as 001).

**Project Type**: existing Rust workspace plus one new library crate (`pulse-explain`).

**Performance Goals**: folded idle <= 1.0 % unchanged; one diagnostic cycle <= 4 ms CPU with the card open `[INFERENCE: target, measure first]`; explain: no idle cost.

**Constraints**: no network code in pulse; read-only; no root; files <= 200 lines; test first; no new dependency; public repo, generic fixtures only.

**Scale/Scope**: 1 to 128 CPUs, thousands of cgroups (descent bounded), up to 8 findings, about 40 new source files, about 25 new test files `[INFERENCE]`.

## Constitution Check

| Principle | Check | Result |
|---|---|---|
| I One core, thin front ends | engine in `pulse-core`, sentences in `pulse-scene`; GUI and TUI files only draw `WhyModel`; parity test SC-007; explain depends on core only | pass |
| II Calm over dense | one folded card, three findings visible, calm line explicit, severity restrained (word plus one accent) | pass |
| III Real pixels | the card is text; no chart is added, so no character-graph fallback arises | pass (no chart) |
| IV Cheap to run | zero reads while folded (counter test); cadence 2 s; slow thread for costly sources; measured, exception ADR draft only if the card alone exceeds 1.0 % | pass for folded; open cost to be measured |
| V Read-only, local, private | unprivileged reads; no socket code anywhere in pulse; explain writes nothing, scrubs by construction, shows the prompt first; ollama's daemon socket is the runtime's, stated | pass, with the runtime caveat stated |
| VI Spec-driven | spec -> plan -> tasks; review checkpoint after tasks; contracts proposed not applied | pass |
| VII Testable increments | each phase has a checkpoint; rules and scrubber testable without hardware or a model | pass |
| VIII Simplicity | no plugin system, no new crate dependency, no new IPC; explain is a function plus a child process | pass |

## Design Approach & Standards

Principles relied on (ids from `engineering_principles`): **CA-1** dependency rule (`pulse-core` <- `pulse-scene` <- front ends; `pulse-explain` -> `pulse-core` only; gui and tui never import it), **CA-2** boundaries carry their own data (kernel text -> typed `DiagSample` -> typed `Finding` -> `WhyModel` text; and `Finding` -> `ExplainInput`, a closed type), **CA-3** use cases explicit (`read_sample`, `Diagnoser::push`, `why_model`, `scrub`, `prompt`, `run`), **CA-4** each boundary has a stated reason (CT-006, CT-007 and amendments), **SOLID-S** one file per source and per rule, **SOLID-D** `run` depends on a `Spawner` trait so the runner is tested with a fake, **SOLID-I** `Spawner` and `Running` have two or three methods, **distributed_design.monolith_first** (one process; explain is a child process spawn, not a service), **testing** rules are fixture-tested without I/O, the scrubber by property, the runner by a fake runtime, **observability** stage and exit reason on stderr only, no telemetry.

- **Solution fit (VIII)**: the smallest design that answers "why slow" is a pure engine over typed counters; the culprit comes from the cgroup tree that `procs` already understands. Deliberately NOT built: a rules DSL or config file for thresholds (a `const` table is enough), a plugin API for sources, history charts of findings, per-finding actions (no kill or renice from the card), NVIDIA support, any root helper, any resident model, a model download, a chat mode.
- **Interface semantics (IX)**: CT-006 never returns `Err` (absent source = `Unavailable`); CT-007 returns exit codes 0/1/5/6/7/8/9/64, one message each, and `ExplainOutcome` typed in the library.
- **C4 architecture (X)**: see `architecture.html` (Context / Container / Component), regenerated from `architecture.json`.

Deviation: none from the constitution. One note for the user: explain spawns a user-installed runtime, so "no network" holds for pulse's own code, not for that runtime's behaviour; the llama-cli preset passes `--offline`, the ollama preset cannot.

### Pattern evaluation

| Pattern / Anti-pattern | Decision | Reason |
|---|---|---|
| Pure function plus explicit state (`Diagnoser::push`) | APPLY | fixture-testable engine with no I/O and no clock (FR-016) |
| State machine per finding (hysteresis counters) | APPLY | stability is a requirement, and sample-counted state is deterministic in tests (FR-020) |
| Immutable snapshot + `Arc` hand-off (extend existing) | APPLY | `Snapshot::diag` follows the `procs` pattern; no shared mutable state |
| Strategy (`RuntimeKind` adapters: llama-cli, ollama, custom) | APPLY | one `RuntimeSpec` shape, three builders; no trait objects needed |
| Test double (`Spawner`/`Running` traits) | APPLY | runner failure matrix without a model (FR-043) |
| Allow-list by construction (closed `ExplainInput`) | APPLY | a blacklist scrubber cannot be proven closed |
| Adapter (WhyModel -> egui widgets / ratatui text) | APPLY | the only place toolkit types appear, as with `procrows` |
| Plugin registry for rules or sources | AVOID | Premature Generalization: ten rules, a closed set |
| Rules as external config / DSL | AVOID | adds a parser and a trust problem; thresholds are a `const` table |
| Event bus for findings | SKIP | the snapshot already carries data to the UI |
| Magic numbers | AVOID | all thresholds, limits and cadences are named constants with the FR id in a comment |
| Stringly-typed scrubbing | AVOID | the reason `ExplainInput` has no `String` field |

## Reuse Table

| Element | Decision | Target (inventory id) | Justification (required for NEW) |
|---|---|---|---|
| `Sampler` cycle, `VisibleSet`, `process_period` cadence | EXTEND | `Sampler`@crates/pulse-core/src/sampler/mod.rs | add `why_slow` and a second cadence beside the process scan |
| `ScanCadence` (every N cycles) | REUSE | `ScanCadence`@crates/pulse-core/src/sampler/cadence.rs | (module-private to `sampler`, used from `diag_cycle.rs` inside it) same rule `ceil(period / interval)`; instantiate with 2 s |
| slow thread (4 s sensors) | EXTEND | `slow`@crates/pulse-core/src/sampler/slow.rs | sources measured over 1 ms may move there |
| per-core `scaling_cur_freq` read | REUSE | `cpu`@crates/pulse-core/src/sampler/cpu.rs | already read on request; avoid a second read |
| disk `stat` parse | REUSE | `disk`@crates/pulse-core/src/sampler/disk.rs | per-device counters are already parsed; extend with ticks and in-flight if missing |
| `UnitPath`, cgroup classification, unit labels | REUSE | `UnitPath`@crates/pulse-core/src/procs/mod.rs | one definition of a unit; the culprit label |
| `CardId`, `FoldState` | EXTEND | `CardId`@crates/pulse-core/src/fold.rs | one new variant `Why` |
| `visible_set` | EXTEND | `visible_set`@crates/pulse-scene/src/visible.rs | one new flag |
| card list and `CardModel` | EXTEND | `cards`@crates/pulse-scene/src/cards/mod.rs | one more card head; at 185 lines it needs a split before the addition (200-line rule) |
| process rows body model and renderers | REUSE | `procrows`@crates/pulse-scene/src/procrows | precedent for a card body that is not `DetailRow`s; `WhyModel` follows it |
| palette tokens | EXTEND | `theme`@crates/pulse-core/src/theme.rs | `Warn` and `Crit` do not exist; CT-002 1.4; the file is 184 lines, so it is split before the addition |
| parity test | EXTEND | `parity`@crates/pulse/tests/parity.rs | add a `DiagReport` fixture |
| CLI and exit codes | EXTEND | `cli`@crates/pulse/src/cli.rs | `Sub::Explain`; `Exit` gains codes 5 to 9 |
| `scripts/idle-run.sh`, `privacy-strace.sh`, `check-lines.sh`, `headless-cage.sh` | REUSE | scripts/ | same measurements as 001 |
| `diag` module (readers, engine, rules) | NEW | — | no existing code reads PSI, vmstat, interrupts, throttle or drm; the engine is the feature |
| `pulse-scene::why` (`WhyModel`, sentences) | NEW | — | one wording for two front ends; nothing in `procrows` produces sentences |
| `pulse-explain` crate | NEW | — | spawning a process and a config file must not enter `pulse-core` or the front ends (CA-1, idle isolation) |
| `Spawner` trait, fake runtime script | NEW | — | the only way to test timeout, memory cap and failure without a model |
| `crates/pulse-core/examples/diag_cost.rs` (cost spike) | NEW | — | per-source timing before the engine is built; precedent `examples/probe.rs` |

## Project Structure

### Documentation (this feature)

```text
specs/002-why-slow/
├── clarifications.md
├── spec.md
├── plan.md                 # this file
├── research.md             # sources, option comparison, cost model
├── data-model.md
├── amendments-proposed.md  # CT-001 1.5, CT-002 1.4, CT-004 1.2 (NOT applied)
├── architecture.json  architecture.html
├── contracts/PLS-WHY-CT-006.md  PLS-WHY-CT-007.md     # Proposed
├── behaviors-snapshot.jsonl  sa-review.md  req-coverage.md
├── testcases.json  tc-coverage.md  trace-matrix.md
├── tasks.md  tasks.jsonl
└── (later, implementation) measurements.md  spike-results.md
```

### Source Code (repository root; every file <= 200 lines)

```text
crates/pulse-core/src/
├── fold.rs                          # + CardId::Why
├── theme.rs  (+ theme/tokens split if over 200)   # + Warn, Crit tokens
├── snapshot.rs                      # + diag
├── diag/
│   ├── mod.rs  types.rs  avail.rs   # Avail<T>, Source, DiagSample
│   ├── read/{mod,psi,vmstat,irq,throttle,freq,blocks,gpu,drivers}.rs
│   ├── cgroup_probe.rs              # bounded descent and top pid
│   ├── engine.rs  hysteresis.rs  rank.rs
│   └── rules/{mod,table,cpu,memory,io,disk,thermal,heldback,irq,gpu}.rs
├── sampler/{mod.rs, diag_cycle.rs}  # owns Diagnoser, cadence, folded = no read
└── tests/fixtures/diag/<case>/{proc,sys,cgroup}/...       # generic names
crates/pulse-scene/src/
├── why/{mod,model,sentences,evidence}.rs    # WhyModel from &Diagnosis
├── visible.rs                       # + why_slow
└── cards/{mod,why}.rs               # split so cards/mod.rs stays <= 200
crates/pulse-gui/src/why.rs          # draws WhyModel with egui
crates/pulse-tui/src/why.rs          # draws WhyModel with ratatui text
crates/pulse-explain/
├── Cargo.toml                       # deps: pulse-core, serde, toml, rustix
└── src/{lib,config,input,scrub,class,prompt,sanitize,runner,watchdog,spawn,adapters}.rs
    tests/{scrub_props,prompt,runner_matrix,config}.rs   + tests/fake-runtime.sh
crates/pulse/src/{cli.rs, exit.rs, explain.rs}   # Sub::Explain, codes 5..9
crates/pulse/tests/{parity.rs, explain_cli.rs}
scripts/{diag-cost.sh, explain-smoke.sh, privacy-strace.sh (extended), privacy-check.sh (extended)}
docs/decisions/ADR-009.md  ADR-010.md  ADR-011   # written during implementation (open Why card, 2026-12-22)
README.md                                                             # sections added at the end
```

**Structure Decision**: one new library crate, because explain needs process spawning, a config file and a model-facing prompt that must never reach the sampler crate or a front end (CA-1, constitution IV and V). Everything else extends existing crates by adding modules, not new layers.

## Key technical decisions

1. **Findings are typed in core, sentences are written in scene.** `Finding` holds kinds, severities and numbers; `pulse-scene::why::sentences` builds the text. Both front ends and `pulse explain` read the same findings; only the scene crate knows English wording of the card; `pulse-explain` reads the typed fields and never the card text.
2. **Engine is pure and owned by the sampler thread.** `Diagnoser::push(DiagSample) -> Diagnosis` has no I/O and no clock; hysteresis counts samples. `Sampler` calls `read_sample` on its own cadence only while `VisibleSet::why_slow`, and `Diagnoser::reset` when the card folds, so a folded card holds no state and does no read.
3. **Cadence.** One diagnostic cycle every `ceil(2 s / interval)` cycles (2 s at the default). At a 5 s interval it is every cycle, so a clear takes at least 20 s (4 samples) and the card help says so.
4. **Culprit by bounded descent.** Start at the cgroup root's children; follow the child with the highest `some avg10` while it holds >= 50 % of its parent's value and >= the finding's entry threshold; depth <= 6, <= 40 reads. Responsible process: from <= 32 `cgroup.procs` members by CPU tick delta (cpu), `VmRSS` (memory), `/proc/<pid>/io` bytes when readable (own processes, io). cgroup v1 or no PSI: unit unknown, finding still shown.
5. **Calm is a result, not an absence.** `Diagnosis::calm` exists only when the engine is ready, no finding is active and no source needed by a rule is unavailable. Otherwise "Nothing found" plus the unavailable line (spec FR-023).
6. **Cost control order.** (1) Folded = no read. (2) Cadence 2 s. (3) Reuse existing reads (per-core frequency, disk `stat`). (4) A source over 1 ms per read goes to the slow thread. (5) Only then an ADR-011 exception, written if and only if the measurement shows the card alone over 1.0 %; this plan does **not** pre-approve an exception.
7. **Explain integration: shell out (a).** `llama-cli` preset recommended; `ollama` supported with weaker guarantees; `custom` argv template. Rejected: in-process llama.cpp (C++ toolchain, memory in pulse's process, no kill), candle or ort (format mismatch, dependency weight). Details: research.md section 4.
8. **Scrub by construction.** `ExplainInput` is a closed struct with no `String`; classes come from path shape; property test over hostile strings (FR-030, SC-008). The prompt template `explain-v1` is a constant.
9. **Runner.** `run(config, prompt, &mut dyn Spawner)`: validate runtime and model (exit 5, 6) before spawning; spawn without a shell; poll every 50 ms for exit, every 200 ms for deadline and `VmRSS`; kill and reap on breach; sanitise and cap output; map to `Reason`. Same process group so Ctrl-C reaches the child; documented limits for SIGTERM and forking runtimes.
10. **Confirmation.** On a tty the prompt is printed and `[y/N]` asked unless `--yes`; `--dry-run` prints and exits 0; off a tty no question (clarification B-7, confirm).
11. **Explain is behind a non-default Cargo feature `explain`** of the `pulse` crate (the user's choice, 2026-12-22, clarification B-6): the default build does not compile `pulse-explain`; the README and the nix package say how to enable it. `ollama` is a secondary adapter, off by default.
12. **`cards/mod.rs` (185 lines) and `theme.rs` (184 lines) are near the 200-line limit**: the first tasks split them (behaviour-preserving) before the card and the tokens are added.

## Proposed ADRs (text lives here; files are written during implementation, not now)

- **ADR-009 diagnostic architecture and sampling cost**: Context: the card needs ten kernel sources; folded idle must stay <= 1.0 %. Decision: sample only while open, cadence 2 s, pure engine, hysteresis in samples, slow thread for sources over 1 ms. Measurement conditions: as ADR-007 (60 s, headless cage). Consequences: first sample shows "checking"; clears take at least 4 samples.
- **ADR-010 explain integration**: Context: the user wants a small local model. Decision: shell out to a user-installed runtime (a) with a closed scrubbed input; llama-cli recommended; ollama weaker; in-process linking and candle rejected. Consequences: no model memory in pulse, runtime must be installed, orphan limit documented, no accuracy claim.
- **ADR-011 card-open idle exception**: **conditional**. Written only if the measured card-alone cost exceeds 1.0 % after the cost steps in decision 6. It would follow ADR-007's format (Context / Decision / Measurement conditions / Consequences) and needs the user's approval.

## Test and verification strategy (maps spec success criteria)

| SC | Method | Where |
|---|---|---|
| SC-001 folded idle | `scripts/idle-run.sh` 60 s per front end under headless cage, all cards folded, after the feature is built in; counter test: 0 diagnostic opens while folded | live + unit |
| SC-002 card-open idle | same script with only the Why card expanded (A and B); recorded in `measurements.md`; exception draft only if > 1.0 % | live |
| SC-003 cycle cost | `diag_cost` example: per-source and total timing over 200 cycles on the reference laptop | live |
| SC-004 findings fixtures | one raising and one non-raising `DiagSample` series per finding type; in-memory | unit |
| SC-005 unavailable | engine with every source `Unavailable`; fixture roots missing each file; no panic; no calm | unit |
| SC-006 hysteresis | replay of an alternating series (60 samples), assert at most 2 list changes and no order swap without a severity change | unit |
| SC-007 parity | `crates/pulse/tests/parity.rs` extended: three fixture diagnoses (findings, calm, unavailable) render through the scene model and both front ends' text extraction | unit |
| SC-008 scrubber | property test (1000+ generated hostile inputs) comparing against benign twins; vocabulary check on every byte | unit |
| SC-009 failure matrix | `tests/runner_matrix.rs` with fake runtime script and fake `Spawner`: no runtime, no model, non-zero, signal, memory cap, timeout, empty, hostile output, Ctrl-C; child gone and reaped | unit + process |
| SC-010 privacy | `scripts/privacy-strace.sh` for 60 s with the card open (A and B) and for a fake-runtime explain; `cargo tree` check for no network crate in `pulse-explain` | live + CI-less |
| SC-011 no privilege | `rg -n "sudo|pkexec|setuid|chmod u\+s"` over new code and scripts; tests run as a normal user | unit |
| SC-012 quality | `scripts/check-lines.sh`, `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`, `Cargo.lock` diff shows no new package | gate |
| SC-013 smoke (optional) | `scripts/explain-smoke.sh` with a model the user names; wall time, peak RSS, CPU vs Vulkan; marked optional | live, optional |
| SC-014 docs | README sections and ADR files exist; a statement of what is not claimed | review |

## Phases

0. **Gate and spike**: the user reviews and freezes CT-006, CT-007 and applies the amendments (DOC); cost spike measures each source (INFRA); split `cards/mod.rs`.
1. **Core readers and fixtures**: `diag` types, readers per source with unavailable paths, cgroup descent, fixtures (US4).
2. **Rules engine**: rules, hysteresis, ranking, calm, warm-up (US1, US2, US3, US7).
3. **Sampler integration**: `VisibleSet::why_slow`, cadence, `Snapshot::diag`, folded = no read, drivers once (US6).
4. **Scene**: `WhyModel`, sentences, tokens, `CardId::Why`, visible set (US1, US2, US5).
5. **Front ends**: GUI card, TUI card, parity test (US5).
6. **Idle measurement**: folded regression and card-open cost, record and decide on ADR-011 (US6).
7. **Explain core**: config, input, scrub, prompt, sanitiser (US9).
8. **Explain runner**: spawn, watchdog, adapters, exit codes, CLI, fake-runtime matrix (US8, US10).
9. **Optional**: hard cap (US11, only if confirmed), real-model smoke (SC-013, only if the user names a model).
10. **Docs and final gates**: README, ADR-009, ADR-010, privacy scripts, all gates, QA task for the user.

## Dependencies (each justified: constitution "no new dependency without justification")

| Crate | Version | Why | Alternative rejected |
|---|---|---|---|
| none new | — | every need is met by `std`, `rustix` (`setpriority`, already used), `serde` + `toml` (config, already used), `clap` (already used) | `llama-cpp-2` (C++ build, in-process model), `candle`/`ort` (format and weight), `reqwest`/`ureq` (network code for what a child process does), `wait-timeout` (a 10-line poll loop replaces it), `regex` (class tables are plain string matches) |
| `rustix` feature `process` | 1.x (existing) | `setpriority` for nice 10 of the child | `libc` (unsafe) |
| external runtime (user installs) | llama.cpp `llama-cli` or ollama | the model engine; not a Cargo dependency, not bundled | in-process linking (decision 7) |

Not used: any HTTP crate (FR-036), any async runtime, any model file in the repository.

## Risks and mitigations

| # | Risk | Mitigation |
|---|---|---|
| R1 | the card-open cost exceeds 1.0 % (unknown source costs) | spike first; cadence, reuse, slow thread; ADR-011 draft only if still over, user decides |
| R2 | thresholds are wrong for real incidents | named defaults in one table; fixtures per value; not claimed as validated; the user's QA looks at a real session |
| R3 | `/proc/interrupts` or drm parse cost on many-core hosts | spike on this host; cap kept sources to 64; move to slow thread |
| R4 | a runtime's flags differ from the preset | `custom` kind; smoke test; flags verified against the installed build, not assumed |
| R5 | memory cap overshoot between polls | soft cap documented; optional hard cap P3; refuse a model over 0.8 x cap |
| R6 | orphan runtime after SIGTERM to pulse | documented limit; same process group; no `unsafe` workaround |
| R7 | scrubber gap through a future field | `ExplainInput` has no `String`; adding a field is a contract change and a property-test update |
| R8 | amendments not authorised | implementation tasks that depend on A1 to A3 are gated by DOC-001; nothing else proceeds past the gate |
| R9 | `cards/mod.rs` (185 lines) and `theme.rs` (184 lines) near the limit | split first (tasks) |
| R10 | real-tree `em check req-coverage 001-pulse` reports REQ-034+ as uncited | shared inventory is checked per feature; reported to the user; each feature is proven in a scratch root |

## Complexity Tracking

| Decision | Why needed | Simpler alternative rejected because |
|---|---|---|
| New crate `pulse-explain` | process spawning, config, prompt stay out of core and front ends (CA-1, idle isolation) | a module in `pulse` binary would make the scrubber and runner untestable as a library and tempt the GUI to link it |
| Closed `ExplainInput` instead of a string filter | privacy by construction, provable | a regex filter on text cannot be shown complete |
| Typed findings plus scene sentences | one wording, explain not coupled to card text | sentences in core would drag presentation into the sampler crate |
| Cgroup descent instead of reading all cgroups | bounded cost (40 reads) | reading every cgroup scales with the number of units |
| Sample-counted hysteresis | deterministic tests, no clock in the engine | time-based hysteresis needs a clock and flaky tests |
| `Spawner` trait | failure matrix without a model | testing only with real processes is slower and cannot simulate a memory breach reliably |
