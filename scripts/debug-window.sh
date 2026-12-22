#!/usr/bin/env bash
# BE-022 / TC-016: run the window with --debug in a private headless cage, quit it with q, and check
# the stderr lines: every line is a `pulse: debug` line, `backend name=` is the asked-for backend and
# `frames drawn=` shows the window really drew. Nothing touches the user's session (see headless-cage.sh).
# usage: debug-window.sh [wayland|x11]     env: PULSE_BIN, PULSE_APP_LD (library path of the dev shell), XDOTOOL (path of xdotool; the x11 case quits the window through it, wtype does not reach an Xwayland client)
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
want=${1:-wayland}
bin=${PULSE_BIN:-${CARGO_TARGET_DIR:-$here/../target}/release/pulse}
err=$(mktemp /tmp/pulse-debug.XXXXXX)
trap 'rm -f "$err"' EXIT
case "$want" in
  wayland) unset_var="" ;;
  x11) unset_var="WAYLAND_DISPLAY" ;; # winit falls back to X11 (Xwayland in cage) when there is no Wayland socket
  *) echo "backend must be wayland or x11" >&2; exit 2 ;;
esac
driver='
  unset NO_COLOR
  hide=$1; shift   # only the app loses WAYLAND_DISPLAY, wtype still needs it
  env ${hide:+-u $hide} LD_LIBRARY_PATH="${PULSE_APP_LD:-}" "$@" 2>"$PULSE_ERR" &
  app=$!
  # the window is up once it has printed its backend; keys sent earlier would be lost
  for _ in $(seq 150); do grep -q "debug backend" "$PULSE_ERR" && break; sleep 0.2; done
  sleep 4
  for _ in $(seq 10); do if [ -n "$hide" ] && [ -n "${XDOTOOL:-}" ]; then "$XDOTOOL" key q; else wtype q; fi; sleep 1.5; kill -0 "$app" 2>/dev/null || break; done
  kill "$app" 2>/dev/null; wait "$app"; echo "exit code: $?" >>"$PULSE_ERR"'
PULSE_ERR=$err "$here/headless-cage.sh" bash -c "$driver" _ "$unset_var" "$bin" --debug --no-state 2>/dev/null || true
cat "$err"
code=$(sed -n 's/^exit code: //p' "$err")
grep -v '^exit code: ' "$err" | grep -vq '^pulse: debug ' && { echo "FAIL: a stderr line is not a debug line"; exit 1; }
grep -q "^pulse: debug backend name=$want\$" "$err" || { echo "FAIL: no 'backend name=$want' line"; exit 1; }
grep -Eq '^pulse: debug frames drawn=[1-9][0-9]* ' "$err" || { echo "FAIL: no 'frames drawn=N' line with N > 0"; exit 1; }
[ "$code" = 0 ] || { echo "FAIL: exit code $code"; exit 1; }
echo "PASS: backend=$want, frames reported, exit 0"
