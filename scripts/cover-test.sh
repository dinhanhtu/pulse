#!/usr/bin/env bash
# R2 probe under the private cage compositor: does an app stop rendering once another window covers it?
# usage: cover-test.sh <app> [app args...]   (PULSE_APP_LD as in idle-run.sh, KITTY_BIN optional)
# The app logs `passes_per_s=` every 5 s; this script starts a covering kitty after 12 s and kills it after 15 s more.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
export PULSE_APP_LOG=${PULSE_APP_LOG:-/tmp/pulse-app-cover.log}
exec "$here/headless-cage.sh" bash -c '
  LD_LIBRARY_PATH="${PULSE_APP_LD:-}" "$@" 2>"$PULSE_APP_LOG" &
  app=$!
  sleep 12
  echo "cover at $(date +%s)" >>/tmp/pulse-cover-marks.txt
  kitty --config NONE sleep 16 2>/dev/null &
  cov=$!
  sleep 6
  grim /tmp/cover-shot.png || true
  sleep 10
  echo "uncover at $(date +%s)" >>/tmp/pulse-cover-marks.txt
  kill "$cov" 2>/dev/null || true
  sleep 11
  kill "$app" 2>/dev/null || true
' _ "$@"
