#!/usr/bin/env bash
# QA-020 / TC-038: the window in a private headless cage at one display scale, optionally on a host
# without fonts, and a screenshot of it. Nothing touches the user's session (see headless-cage.sh).
# Wayland: the cage output is scaled with wlr-randr. X11 (Xwayland in cage): winit reads WINIT_X11_SCALE_FACTOR.
# usage: qa-display.sh <wayland|x11> <scale> <out.png> [--no-fonts]
# env: PULSE_BIN, PULSE_APP_LD (dev shell library path), XDOTOOL (needed for x11, quits the window), PULSE_SETTLE (seconds before the screenshot, default 5; charts fill at one sample per second)
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
backend=${1:?wayland|x11} scale=${2:?scale} out=$(realpath -m "${3:?out.png}") fonts=${4:-}
bin=${PULSE_BIN:-${CARGO_TARGET_DIR:-$here/../target}/release/pulse}
work=$(mktemp -d /tmp/pulse-display.XXXXXX)
trap 'rm -f "$work"/err "$work"/state/pulse/* ; rmdir "$work"/home "$work"/state/pulse "$work"/state "$work" 2>/dev/null || true' EXIT
mkdir -p "$work/home" "$work/state"
hide=""; [ "$backend" = x11 ] && hide=WAYLAND_DISPLAY
extra=()
if [ "$fonts" = --no-fonts ]; then
  # no fontconfig file, no data dirs, an empty home: the host offers no font at all
  extra=(FONTCONFIG_FILE=/nonexistent FONTCONFIG_PATH=/nonexistent XDG_DATA_DIRS=/nonexistent XDG_DATA_HOME="$work/home" HOME="$work/home")
fi
driver='
  unset NO_COLOR
  hide=$1; shift
  out=$1; shift
  scale=$1; shift
  # on Wayland the compositor output carries the scale (cage answers wlr-output-management)
  [ -z "$hide" ] && wlr-randr --output "$(wlr-randr | head -1 | cut -d" " -f1)" --scale "$scale"
  env ${hide:+-u $hide} LD_LIBRARY_PATH="${PULSE_APP_LD:-}" "$@" 2>"$PULSE_ERR" &
  app=$!
  for _ in $(seq 150); do grep -q "debug backend" "$PULSE_ERR" && break; sleep 0.2; done
  sleep "${PULSE_SETTLE:-5}"
  grim "$out"
  for _ in $(seq 10); do if [ -n "$hide" ] && [ -n "${XDOTOOL:-}" ]; then "$XDOTOOL" key q; else wtype q; fi; sleep 1.5; kill -0 "$app" 2>/dev/null || break; done
  kill "$app" 2>/dev/null; wait "$app"; echo "exit code: $?" >>"$PULSE_ERR"'
PULSE_ERR=$work/err "$here/headless-cage.sh" bash -c "$driver" _ "$hide" "$out" "$scale" \
  WINIT_X11_SCALE_FACTOR="$scale" ${extra[@]+"${extra[@]}"} "$bin" --debug --no-state 2>/dev/null || true
cat "$work/err"
echo "screenshot: $out ($(file -b "$out" | grep -o '[0-9]* x [0-9]*' | head -1))"
grep -q '^exit code: 0$' "$work/err" || { echo "FAIL: window did not exit 0"; exit 1; }
grep -Eq '^pulse: debug frames drawn=[1-9]' "$work/err" || { echo "FAIL: no frames drawn"; exit 1; }
echo "PASS: $backend scale=$scale ${fonts:-with host fonts}"
