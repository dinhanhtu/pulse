# Idea: Full-width layout for the "Why slow?" card

Status: idea capture.

## Problem

In the dark and light captures (`docs/output/qa019-win-*.png` and `docs/output/qa019-tui-*.png`), the first six cards fill two balanced 3-column rows, leaving `Why slow?` alone in column 1 of row 3 with two-thirds of the row empty. When expanded (`qa006-win-2-expanded.png`, `qa006-tui-2-expanded.png`), the card stays squeezed into one third of the width, forcing findings and driver rows into a narrow column.

## Goal

Give `Why slow?` a full-width row matching the `Processes` card below it, in both the window (egui) and terminal (ratatui) front ends.

## Scope

- Lay out `CardId::Why` across the full container width in both `pulse-gui` and `pulse-tui`, directly above `Processes`.
- Verify both folded (`Open to check`) and expanded states (calm, findings, and driver list) at standard and narrow widths (`small.rs` in `pulse-tui`).
- Check keyboard focus order (`Tab` / `Shift+Tab` / `Return`) and pointer hit-testing stay intact after the layout change.
- Update any affected layout tests and golden screenshots (`why-dark.png`, `why-light.png`).

## Constraints

- Keep both front ends visually aligned and driven by the same `CardModel` / `WhyModel` in `pulse-scene`.
- No new dependencies; keep card spacing and border/focus styling consistent with `Processes`.
- Preserve `<= 200` line limit per `.rs` file (`scripts/check-lines.sh`).
