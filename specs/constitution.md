# pulse Constitution

## Project Identity

- **Project Code (PROJ)**: `PLS`

Short for "pulse". Checked against the codes already used under `~/Develop` (AIW, DFN, KFU, KOU,
SCB): no collision. Declared once; never changed.

## Core Principles

### I. One Core, Thin Front Ends
All sampling, history, grouping, process actions, fold state, theme and chart geometry live in
toolkit-free crates. The window front end and the terminal front end only translate that model to
pixels and input. A rule that exists twice (once per front end) is a defect.

### II. Calm Over Dense
Few cards, restrained palette, no grid clutter, everything detailed is one fold away. When in doubt,
show less and fold it.

### III. Real Pixels, Never Character Graphs
Charts are anti-aliased pixel graphics in both front ends. The terminal front end sends images
(kitty graphics, sixel). A terminal without image support gets a clear message, not block or
braille glyph charts.

### IV. Cheap To Run (NON-NEGOTIABLE)
pulse must not become the load it measures. Sample about once per second, render only when data
changes or an animation runs, sample only what is visible, and keep idle CPU below about 1%. A
change that breaks the idle budget is rejected until measured and fixed.

### V. Read-Only, Local, Private
No network sockets, no telemetry, no files written outside its own state directory. System state
changes (signals, renice) happen only on an explicit user action, after a confirmation, for the
user's own processes, and are never silent.

### VI. Spec-Driven Development
Every feature starts as a specification, becomes a plan, then decomposes into tasks. No
implementation begins without an approved spec. Human confirmation is required at the review
checkpoint after tasks.

### VII. Testable Increments
Core logic is tested against fixture `/proc`, `/sys` and cgroup snapshots (no live machine
needed). Rendering is tested headlessly against a stored image within a tolerance. Each phase
(core, window, terminal) ships and verifies on its own.

### VIII. Simplicity
Minimal viable solution. No plugin system, no premature abstraction. Three similar lines beat a
helper. YAGNI applies.

## Code Quality Rules

{
  "file_max_lines": 200,
  "require_tests_on_change": true,
  "no_unused_imports": true,
  "no_refactor_outside_scope": true,
  "no_new_dependency_without_justification": true,
  "comments": "why_only",
  "lint_scope": "changed_files_only",
  "rust": "cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test --workspace"
}

## Technology Constraints

- Rust (edition 2024, stable toolchain), a Cargo workspace.
- Linux only for v1 (kernel with cgroup v2). NixOS + Hyprland (Wayland) is the primary target.
- A Nix flake provides the dev shell and the package; runtime GPU/Wayland libraries must be found
  without manual `LD_LIBRARY_PATH` work.

## Governance

This constitution supersedes other practices for this repo. Amendments are documented in the
commit that changes it. Complexity must be justified in `plan.md` (Complexity Tracking).

**Version**: 1.0.0 | **Ratified**: 2026-12-21 | **Last Amended**: 2026-12-21
