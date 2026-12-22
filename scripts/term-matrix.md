# Terminal matrix (QA-013, QA-014; TC-024, TC-025, TC-031)

`pulse tui` in real terminals, each inside the private headless `cage -d` compositor
(`scripts/headless-cage.sh`), 1280x720, grim screenshots taken. Screenshots of the real app were removed from the public repo (they showed a real session); the results below stand as recorded. Kept in `specs/001-pulse/evidence/`: the tmux refusal text, the too-small message and the cursor-shape probes.
Environment for every run: `NO_COLOR` and `LD_LIBRARY_PATH` unset. Host: Linux, rustc 1.99.1, tmux 3.8.

| Terminal | Protocol chosen | Result | Screenshot |
|---|---|---|---|
| kitty (host) | kitty, detected | 6 cards, real pixel charts, no artefacts | (screenshot removed) |
| ghostty 1.4.0 (host) | kitty, detected | same layout, bold value font | (screenshot removed) |
| foot 1.28.0 (nix store, see below) | sixel, DA1 attribute 4 | 6 cards, sixel charts on the card colour, no visible box | (screenshot removed) |
| tmux 3.8 in kitty, `allow-passthrough on` | kitty via DCS passthrough | charts in the right cells | (screenshot removed) |
| tmux 3.8 in foot, `allow-passthrough on` | sixel via DCS passthrough | charts in the right cells | (screenshot removed) |
| tmux 3.8 in kitty, `allow-passthrough off` | none, refused | refusal text, exit 3, no graphs | `tmux-passthrough-off.png` |
| a pty that answers nothing | none | query, 500 ms wait, 4-line message, exit 3, no alternate screen | (text, `script -qc`) |

foot is not installed on the host. It was built with
`nix build --inputs-from path:$HOME/Develop/pulse nixpkgs#foot` and run from its store path under
cage; the check is real, the install is not.

Sixel needs the real terminal background colour: the chart pixels are composited over the card
colour `#1C2027` (see the Phase 1 finding). Pixel check on the foot screenshot (removed from the public repo; it showed a real session): chart region
`(28,33,38)` against the text-row card `(28,32,39)`, one unit apart, so no darker box.

## Findings

- **tmux and the cursor.** tmux puts its own cursor back after every passthrough string, and
  kitty and foot place an image where the cursor is when the image ends. A cursor move in a DCS of
  its own, or in the first chunk, is undone. In tmux the move therefore travels inside the last
  kitty chunk (and in the same string as the sixel); direct output is unchanged (move, then
  chunks). Before this fix the charts landed in the wrong cells in tmux, in both protocols.
- **`NO_COLOR`.** crossterm honours `NO_COLOR`: with it set, the text colours and card
  backgrounds vanish while the chart images stay coloured. Not changed.
- **icy_sixel 0.7** emits `ESC P 9;1;0 q " 1;1;W;H`; CT-005 gives `P0;1;q`. The bytes are icy's;
  the contract text is unchanged. Both draw in foot.
- **Not verified:** terminal resize with images on screen (FE-022, Phase 10), tmux window switching
  with an image on screen, SSH, Termius, a Linux console without graphics beyond the
  no-protocol path.

# Phase 10 matrix (QA-016, TC-030, TC-031, TC-033)

`scripts/term-drive.sh <terminal> <steps file> <command>` starts one terminal as the only client of the
private cage (1280x720), sends real key presses with `wtype`, resizes the compositor output with
`wlr-randr` (which resizes the fullscreen terminal window) and takes `grim` screenshots into
`specs/001-pulse/evidence/phase10/`. The command is a script that starts a throwaway
`sleep 600.123` and then `pulse --no-state tui`; the process-action step terminates only that sleeper.

Every terminal ran the same steps: folded, `Tab` `Enter` (CPU card expands), `/` and `600.123` (search),
`Enter`, six `Down` (cursor on the sleeper), `x` (confirm dialog), `y` (TERM sent), then the output
resized to 900x560, to 300x120 (too small) and back to 1280x720. Screenshots were `<terminal>-1` to `-9`; all were removed from the public repo (they showed a real session) except `<terminal>-8-too-small.png`.

| Terminal | Folded | Expanded CPU | Search + row | Dialog | After TERM | 900x560 | Too small | Restored |
|---|---|---|---|---|---|---|---|---|
| kitty | 6 cards + panel line | 7 core rows, `+9 more` | list narrows to the sleeper | Cancel is the default button | toast `Done: send TERM ...` | 2 columns, first grid row scrolled out | the too-small message, no images | 3 columns, all 6 charts back |
| ghostty 1.4.0 | same | same | same | same | same | 2 columns, first grid row scrolled out | `46x9 cells, pulse needs 40x15` | same (a stray hollow cursor box beside the selected row) |
| foot 1.28.0 (sixel) | same | same | same | same | same | 3 columns, all 6 cards (cells are smaller) | `50x9 cells, pulse needs 40x15` | same |

| tmux 3.8 in kitty | Result | Screenshot |
|---|---|---|
| `allow-passthrough on` | kitty images in the right cells; `Tab` `Enter` expands CPU; `q` leaves | (screenshots removed) |
| `allow-passthrough off` | no images, refusal and `fix: tmux set -g allow-passthrough on`, exit 3 | `tmux-in-kitty-off.png` |

## Findings

- **Scroll after growing.** After a shrink-then-grow resize in foot with the process panel focused, the
  cards stayed scrolled and the top row stayed out of view with blank rows below (the layout only ever
  scrolled forward). Fixed in `layout::plan`; test `growing_the_terminal_pulls_a_stale_scroll_back_...`.
- At 900x560 the cards are in two columns and, with the panel focused, the first grid row is scrolled out
  of view to give the panel room (by design, `Anchor::Panel`).
- A killed sleeper stays listed as a zombie (`0 B`) until its parent exits; its parent here is `pulse`
  itself (the command script `exec`s it).
- **Not verified:** tmux in foot (sixel through passthrough) in Phase 10, tmux window switching with an
  image on screen, SSH, Termius.

## Phase 11: stray cursor box in ghostty

Evidence was in `specs/001-pulse/evidence/phase11/`; the screenshots of the real app were removed from the public repo (they showed a real session) and the cursor probes `ghostty-ctl-hidden.png` and `ghostty-ctl-shown.png` are kept. `ghostty-repro-*` is the old binary (box visible),
`*-final-*` the rebuilt one (no box in ghostty, kitty or foot).

- **What it is.** The hollow box is ghostty's unfocused-window cursor. Under cage the window never has
  focus. A script that only prints `ESC[?25h` shows the same shape as a thin hollow bar
  (`ghostty-ctl-shown.png`).
- **Pulse's own part (fixed).** `Screen::rebuild` dropped the old ratatui `Terminal`; its `Drop` writes
  `ESC[?25h`. The next draw hid the cursor again a few kB later, but ghostty had rendered a frame in
  between and kept the box where the cursor was at that moment (beside the focused card). Every
  layout change, resize and theme change did this, not only a resize. The raw stream of the old binary,
  captured on a pty, was `hide hide hide SHOW hide hide`, ending hidden; the box stayed anyway.
  Test `crates/pulse/tests/tui_cursor.rs`: no `ESC[?25h` before quit. Red on the old code (shown at byte
  607186, right after a delete-all and `ESC[2J`), green after `rebuild` resizes the kept `Terminal`.
- **Ghostty's part (not fixable by pulse).** Once ghostty has rendered a frame with the cursor visible,
  a later `ESC[?25l` does not remove the box. Replaying 240 bytes (`ESC[?1049h ESC[?25l ESC[2J ESC[H`)
  after a 2 s pause leaves a box at the top-left; the same bytes with no pause do not; hiding first
  and entering the alternate screen 0.6 s later, or clearing again after the hide, still leave it. A
  program started from a prompt has a visible cursor on the main screen first, so launching `pulse tui`
  from a shell in ghostty can still leave a box at the old prompt position. Not verified in a focused
  ghostty window or in the user's own ghostty configuration (cage has no focus).
- **Focus differs between terminals for the same keys.** In the repro keys (`Tab Return Return / 600.123
  Return Down x6`) ghostty and kitty ended with the Battery card focused, foot with the process row
  selected. Not investigated; the box is unrelated to it.
