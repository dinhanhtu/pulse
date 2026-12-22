# Contract: PLS-MON-CT-005 — Terminal graphics emitters (pulse-tui)

**Contract ID**: `PLS-MON-CT-005`
**Type**: Event/Message (escape-sequence protocol boundary inside `pulse-tui`)
**Version**: 1.2 (2026-12-22)
**Status**: Frozen (re-frozen at 1.2 by ADR-008; 1.1 by ADR-003; 1.0 was frozen by PLS-MON-DOC-001)
**Maps to**: FR(s) `[PLS-MON-FR-024, PLS-MON-FR-026, PLS-MON-FR-027, PLS-MON-FR-028, PLS-MON-FR-030, PLS-MON-FR-031, PLS-MON-FR-033]` · User story `[US5, US6]`

## Operation

- **Summary**: A small trait hides the protocol: `detect()` chooses it, `place()` puts an RGBA buffer at a cell rectangle (replacing the previous image for the same id), `remove()` deletes it.
- **Signature**:
  ```text
  detect(io: &mut TermIo, forced: Option<Protocol>, env: &Env) -> Result<TerminalCaps, NoGraphics>
  trait ImageSink { fn place(&mut self, id: ImageId, rect_cells: Rect, rgba: &PixelBuf) -> io::Result<()>;
                    fn remove(&mut self, id: ImageId) -> io::Result<()>; fn remove_all(&mut self) -> io::Result<()>; }
  KittySink::new(passthrough: bool), SixelSink::new(bg: Rgb, passthrough: bool)
  ```
- **Wire facts**: kitty: `ESC _ G a=T,f=32,s=W,v=H,i=ID,c=cols,r=rows,q=2,m=<0|1>;<base64 <=4096 B> ESC \`, replace by re-sending the same `i=`, delete `a=d,d=i,i=ID`; sixel: DCS `P0;1;q` raster attributes, palette <= 256, composited over the card colour (no alpha); tmux: each sequence wrapped as `ESC P tmux; <ESC doubled> ESC \` when passthrough is on.
- **Auth**: none.

## Request / Response

| Input | Constraint |
|---|---|
| `rgba` | width x height equal to `rect_cells` x `cell_px` exactly (the sink never scales) |
| `id` | stable per chart so a re-send replaces in place |
| detection | send kitty query + DA1; wait <= 500 ms; kitty reply before the DA1 reply means kitty; DA1 attribute 4 means sixel; neither -> `NoGraphics`. **Inside tmux** (spike INFRA-006): wrap the kitty query in DCS passthrough and do not stop at the DA1 reply, because tmux answers DA1 itself before the outer terminal's passthrough reply arrives; only the kitty reply or the 500 ms timeout ends the wait. Read the tmux setting with `tmux show-options -Apqv allow-passthrough` (`-A` is needed to see an inherited value). |

**Success**: `TerminalCaps { graphics, cell_px, in_tmux, passthrough }`.

**Errors**: `NoGraphics { reason }` (reason: `timeout`, `tmux_no_passthrough`, `not_a_tty`); `io::Error` on write failure is fatal and triggers terminal restore.

## Load & Limits

- At most 30 `place` calls per second overall; a `place` for unchanged pixels is skipped by the caller (hash compare).
- Chunking: payload split at 4096 bytes; a single `place` of a 600x120 RGBA image is ~290 KB raw (`to measure` after base64): the redraw policy (next section) keeps this at one per chart per redraw.

## Chart redraw cadence (1.2, ADR-008)

The caller redraws a chart image on a schedule counted in samples, not in seconds:

1. **Schedule.** The first sample draws every chart. After that a redraw is due on every `n`-th sample, `n = ceil(2 s / interval)`, and `n = 1` when `interval >= 2 s` (the schedule follows the interval; 2 s is a floor on the redraw period only when `interval < 2 s`). At the default 1 s that is `t = 0, 2, 4 s` and not `t = 1, 3 s`; at 1.5 s every 2nd sample (3 s); at 0.5 s every 4th (2 s); at 2 s or more every sample.
2. **Text is not throttled.** Card titles, values and subtitles are rebuilt and painted on every sample. Only the images wait for the schedule; between two redraws a chart shows the outline of the last redraw.
3. **Immediate redraw.** A resize, a theme change and a fold change (anything that changes a chart's cells or colours) redraw at once, outside the schedule, and restart the count: the next scheduled redraw is `n` samples later.
4. **Changed-only.** At a redraw, a chart whose picture hash is unchanged is still not sent (FR-027), and the 30 per second limit applies as before. The cadence adds a limit; it removes none.

## Changelog

| Version | Date | Change | Why / evidence |
|---|---|---|---|
| 1.2 | 2026-12-22 | Added "Chart redraw cadence": chart images redraw every `ceil(2 s / interval)`-th sample (`n = 1` at 2 s or more), text every sample, immediate redraw on resize, theme and fold changes | ADR-008: B idle CPU was 1.22-1.25 % against the 1.0 % limit with six charts sent every second (`measurements.md`, "Terminal front end idle (Phase 9)") |
| 1.1 | 2026-12-21 | No content change; re-frozen at 1.1 with the set (ADR-003) | the whole contract set shares one frozen version |
| 1.0 | 2026-12-21 | First frozen version | PLS-MON-DOC-001 |
