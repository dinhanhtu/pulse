# Clarifications — why slow

**User answers 2026-12-22 (all recommended answers approved):** B-1, B-5, B-6, B-7, C-1, C-5, C-7, C-8 confirmed. B-6 resolved as a NON-default Cargo feature `explain` (not "always compiled in"). C-1: `llama-cli` primary, `ollama` a secondary adapter OFF by default. C-7: the optional hard cap is in scope. C-5: amendments authorised and applied (task PLS-WHY-DOC-001, ADR-009, ADR-010). Prompt confirmation is `[y/N]` on a terminal (default no), direct when not a terminal. Card folded text "Open to check". Optional smoke: ollama with `qwen2.5-coder:3b`, never in the default test run.

**Status:** NO BLOCKERS — 16 items, none stops the spec. Each carries the default the spec adopts. The items marked **confirm** are choices the user may want to override before implementation; nothing in the plan is irreversible.
**Generated:** 2026-12-22
**Sources reviewed:** docs/input/why-slow.md (all of it), specs/001-pulse/contracts/PLS-MON-CT-001..005.md, ADR-007

The brief authorised the user's own decisions on scope (both parts approved) and left details to the plan. Items are recorded as ✅ with the adopted default and the reason. Only the user can turn a ✅ into a ❌.

---

## B — Ambiguous Requirements

| # | Source | The text says | Interpretations | Adopted default | Status |
|---|--------|---------------|-----------------|-----------------|--------|
| B-1 | why-slow.md:39 | "sampled only while the card is open" | does a folded card show a live headline? | No. A folded card shows fixed text ("Open to check") and reads nothing. A live headline would need sampling while folded and break the folded idle rule (ADR-007). | ✅ **confirm** |
| B-2 | why-slow.md:38 | "stable (hysteresis, no flicker)" | what counts as flicker? | A finding appears after 2 consecutive over-threshold diagnostic samples and disappears after 4 consecutive samples below 70 % of the entry threshold; order never follows current values. Numbers inside a finding refresh, its sentence and severity do not flip back and forth. | ✅ |
| B-3 | why-slow.md:21 | "calm explicit result" | what if a source is missing? | "Nothing found" is not "nothing wrong": when a source needed for a rule is unavailable the card says which, instead of claiming all is calm. | ✅ |
| B-4 | why-slow.md:36 | "graceful unavailable path" | show or hide missing sources? | Listed once, in one dim line at the bottom of the open card ("Not available here: ..."). Never an error colour. | ✅ |
| B-5 | why-slow.md:40 | "cost with the card open is measured" | against which limit? | Card open alone: target at most 1.0 % of one core, the folded limit. Card open together with the Processes panel is already covered by ADR-007 and is only measured. If the first target fails, the plan proposes an ADR-007-style exception (user decides). | ✅ **confirm** |
| B-6 | why-slow.md:44 | "off by default" for explain | a Cargo feature, or runtime only? | RESOLVED by the user 2026-12-22: a non-default Cargo feature `explain`. (Original default: runtime only, the subcommand is always compiled in (no new dependency, about 0 binary cost) and does nothing unless the user runs it and a runtime is configured.) | ✅ **confirm** |
| B-7 | why-slow.md:54 | "shown before it is sent when run interactively" | always, or only with a flag? | On a terminal the prompt is printed and a yes/no is asked (default no) unless `--yes`; `--dry-run` prints and stops. Without a terminal (script, pipe) it runs without asking. | ✅ **confirm** |
| B-8 | why-slow.md:45-46 | "unit names only as generic classes, or removed" | which classes? | Removed. Only a class is kept: user session, system service, application, container, unknown. Class comes from the shape of the cgroup path, never from its name. | ✅ |

## C — Architecture Decisions

| # | Decision | Recommendation | Status |
|---|----------|----------------|--------|
| C-1 | **confirm** How is explain run: shell out, link llama.cpp, other? | Shell out to a runtime the user installs: `llama-cli` preferred, `ollama` supported with weaker guarantees (it needs its daemon). Details and rejected options in research.md section 4. | ✅ |
| C-2 | Where does the finding text come from? | Core holds typed findings (no sentences); `pulse-scene` writes the sentence and the card body; `pulse-explain` reads only the typed fields. One source of text for both front ends. | ✅ |
| C-3 | Card body model | A `WhyModel` in `pulse-scene` next to the process rows (same precedent as `procrows`); the card head is a normal `CardModel`. | ✅ |
| C-4 | Where do explain's files live? | New crate `pulse-explain` (scrub, prompt, config, runner). No GUI, terminal or network dependency. Keeps process spawning out of `pulse-core`. | ✅ |
| C-5 | Contract changes | Proposed, not applied: CT-001 1.5, CT-002 1.4, CT-004 1.2 amendments and new contracts CT-006 and CT-007, in `amendments-proposed.md` and `contracts/`. A DOC task freezes them after the user agrees. | ✅ **confirm** |
| C-6 | Card position and key | After Gpu, before Processes. No new key: `Tab`, `Enter`, click as for every card. | ✅ |
| C-7 | Memory cap mechanism | Always a polled resident-size watchdog (std only). An optional hard cap through a transient user systemd scope is a P3 story, built only if the user confirms. | ✅ **confirm** |
| C-8 | Requirements inventory | New requirements REQ-034 to REQ-070 are added to the shared `docs/input/requirements-inventory.json`. `em check req-coverage` checks every REQ in that file against one feature, so it now reports them as missing for 001-pulse. See the report. | ✅ **confirm** |

## E — Open Questions Needing Evidence (not blockers)

| # | Question | How it gets answered |
|---|----------|----------------------|
| E-1 | Does each source cost under 1 ms per read on the reference laptop? `scaling_cur_freq` and the drm files may involve hardware round trips. | Task spike: per-source timing before the engine is built; a source over 1 ms moves to the 4 s slow thread. |
| E-2 | Does the card-open cost stay under 1.0 %? | Idle measurement tasks, same method as ADR-007 (60 s utime+stime, headless cage). |
| E-3 | Does a 0.5 to 3 B model give useful text on this PC, CPU against Vulkan? | Optional smoke test with a model the user names. No accuracy claim either way. |
