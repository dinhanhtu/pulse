# Contract: PLS-MON-CT-002 — Scene model and chart geometry (pulse-scene -> A and B)

**Contract ID**: `PLS-MON-CT-002`
**Type**: Rust crate API / UI prop-contract (library boundary `pulse-scene`)
**Version**: 1.4 (2026-12-22)
**Status**: Frozen (re-frozen at 1.4 by ADR-009, authorised by the user 2026-12-22; re-frozen at 1.3 by ADR-005; 1.1 by ADR-003; 1.0 by PLS-MON-DOC-001)
**Maps to**: FR(s) `[PLS-MON-FR-009, PLS-MON-FR-010, PLS-MON-FR-011, PLS-MON-FR-012, PLS-MON-FR-013, PLS-MON-FR-026]` · User story `[US1, US2, US5]`

## Operation

- **Summary**: Turns a `Snapshot`, `History` and `FoldState` into a toolkit-free list of cards and, per chart, a flattened outline. Both front ends only translate this to pixels.
- **Signature**:
  ```text
  scene::cards(snap: &Snapshot, hist: &History, fold: &FoldState) -> Vec<CardModel>
  CardModel { id: CardId, title: String, value: String, subtitle: String, accent: Token,
              chart: Option<ChartSpec>, detail: Vec<DetailRow>, expanded: bool }
  DetailRow { label: String, value: String, chart: Option<ChartSpec> }          // per-core, per-disk, per-interface
  ChartSpec { series: SeriesId, scale: ScaleMode }
  ScaleMode = Fixed(Range<f32>) /* percent charts: Fixed(0.0..100.0), the scale never moves */ | AutoRate /* eased, see scale_state */
  scene::chart_geometry(spec: &ChartSpec, hist: &History, size_px: (f32,f32), phase: f32, scale_state: &mut ScaleState) -> ChartGeometry
  ChartGeometry { outline: Vec<[f32;2]> /*flattened, left to right, pixel coords, y down*/, baseline_y: f32,
                  segments: Vec<Range<usize>> /*gaps split the outline*/, scale_max: f32 }
  scene::palette(theme: ThemeChoice) -> &'static Palette                          // tokens come from pulse-core
  scene::format::{bytes, rate, percent, cpu_share, temp}(..) -> String                    // the single formatter
  scene::proc_rows(table: &ProcTable, fold: &FoldState, users: &UserNames) -> Vec<ProcRow>
  ProcRow { kind: Group|Process, depth: u16, label: String, cpu: f32, mem: u64, count: u32 /*processes in subtree, groups*/,
            pid: Option<u32>, user: String, nice: i32, unit: UnitPath, open: Option<bool> /*Some only for groups*/ }
  scene::why_model(d: &Diagnosis, interval: Duration) -> WhyModel                // (1.4) the "why slow" card body, one wording for A and B
  WhyModel { headline: String, rows: Vec<WhyRow>, unavailable_line: Option<String>, drivers: Option<String>, help: String }
  WhyRow { severity: Severity, word: String, sentence: String, evidence: String, who: Option<String> }
  scene::keys::{Key, KeyMode, Command, map(key: Key, mode: KeyMode) -> Option<Command>, apply_view(cmd, &mut FoldState, &mut KeyMode) -> bool}
  ```
- **Auth**: none.

## Request / Response

| Input | Constraint |
|---|---|
| `size_px` | both > 0; geometry for width `w` has at most `w` x 2 points after flattening (0.25 px tolerance) |
| `phase` | 0.0 <= phase < 1.0. The window is `series.cap()` samples wide with the newest sample at the right edge at phase 0.0. As phase goes 0 -> 1 the whole outline scrolls left by `phase` of one sample step and the newest value is held flat out to the right edge (a "hold tail"). The caller resets phase to 0 when a new sample arrives; the outline then has a small step of at most one sample interval of scroll (known, documented) |
| `scale_state` | holds the eased maximum. Target = the next 1-2-5 step (1, 2, 5, 10, ...) at or above the data maximum, never below the floor: data under 1024 B/s is treated as 1024, so the smallest scale is 2000 B/s. Growth follows the target at most 25% per frame (so an immediate jump in data becomes a ramp of frames, never a jump larger than 25%); shrinking starts only when the target is below 80% of the current scale and then falls 2% per frame (settles inside 2000..2500 for idle data) |

**Success**: deterministic output for equal inputs (golden-testable). The outline never exceeds the data maximum (monotone cubic, no overshoot).

**Errors**: none at runtime; invalid sizes are a programming error (debug assert); empty history returns an empty outline.

## Load & Limits

- `chart_geometry` <= 100 us for a 300-sample series at 600 px width (target, to measure); allocation-free after warm-up by reusing the caller's `ChartGeometry` buffer (`&mut` variant).
- Parity rule (SC-009): neither front end defines its own card list, formatters, fold ops or colours.

## Process rows and key map (shared by A and B)

- `proc_rows` returns grouped rows (own processes of a unit first, then child units; units sorted by the fold's sort key, by cpu or mem total, or by name for Name/Pid/User; the root cgroup row is skipped) or the flat list. A non-empty filter hides groups without a match and shows folded groups that contain one. `ProcRow.open` is `Some` only for groups and says whether the members are listed.
- `keys::map` is pure: arrows, `j k h l`, Tab/BackTab move focus, Enter and Space toggle, `q` and Ctrl-c quit, `f` grouped/flat, `/` starts the filter, `c m p n u` sort, `t` theme, `x X z Z` signals, `r` renice, Esc cancels. In `KeyMode::Filter` letters are text. `apply_view` applies the view-only commands to `FoldState`; focus, signals and quit stay with the front end.
- Formatters: `percent` is a share of a whole and clamps to 0..=100 (cards, per-core, disk, battery). `cpu_share` is a share of one core, for process and unit CPU: no upper clamp (a unit on six cores reads `593%`), negatives and non-finite values read `0.0%`, one decimal below 10 and none above, the same digit rule as `percent`. A and B both call it; neither keeps its own.
- **Why-slow card (1.4)**: `CardId::Why` (serde `"why"`), placed after Gpu and before Processes. Folded it reads "Open to check" and costs no diagnostic read. `visible_set` sets `VisibleSet::why_slow` when the Why card is expanded. `why_model` holds every sentence: neither front end writes its own text (SC-009). At most 3 rows are shown, 8 are listed; severity is a word plus the `Warn`/`Crit` accent, never colour alone. `Warn` and `Crit` are new palette tokens in both themes; every one holds >= 3:1 on the card (unit test), like the accents.
- The palette has an `AccentGpu` token (dark `#e58fc4`, light `#a8327f`) next to the other accents; every accent holds >= 3:1 on the card (unit test).

## Changelog

| Version | Date | Change | Why / evidence |
|---|---|---|---|
| 1.4 | 2026-12-22 | `CardId::Why`; `pulse-scene::why` with `WhyModel`, `WhyRow` and `why_model()`; `visible_set` sets `why_slow` for an expanded Why card; `Warn` and `Crit` palette tokens with a 3:1 contrast test; card order Gpu, Why, Processes | ADR-009; feature 002, authorised by the user 2026-12-22 (task PLS-WHY-DOC-001); parity test `crates/pulse/tests/parity.rs` |
| 1.3 | 2026-12-21 | `format::cpu_share` added: process and unit CPU text without the 100 % clamp that `percent` applies; `percent` unchanged. There is no 1.2 of this contract (1.2 was CT-001, ADR-004); the user named 1.3. | ADR-005; `format::tests::cpu_share_is_not_clamped_and_trims_like_percent`, GUI `the_cpu_column_shows_a_multi_core_share_unclamped` |
| 1.1 | 2026-12-21 | `phase` wording matches the implementation (scroll left, hold tail); rate scale: 1-2-5 ladder, floor 1024 (smallest scale 2000 B/s), 25% per-frame growth cap, 2%-per-frame shrink below 80%; process-row model, key map, `ScaleMode::Fixed(Range<f32>)` specified; `AccentGpu` palette token added | Phase 2 report items 9-14: `crates/pulse-scene/tests/ct002*.rs`, `scale.rs` tests; "grows immediately" and "<= 25% jump" in 1.0 contradicted each other |
| 1.0 | 2026-12-21 | First frozen version | PLS-MON-DOC-001 |
