#!/usr/bin/env bash
# QA-020 / TC-038: two windows at once, each with its own state directory, in a private headless cage
# (see headless-cage.sh). Instance A expands the first card, instance B the second; both must stay
# alive together and each must save only its own choice.
# usage: qa-instances.sh [shot.png]     env: PULSE_BIN, PULSE_APP_LD
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
bin=${PULSE_BIN:-${CARGO_TARGET_DIR:-$here/../target}/release/pulse}
shot=$(realpath -m "${1:-/dev/null}")
work=$(mktemp -d /tmp/pulse-instances.XXXXXX)
trap 'rm -f "$work"/A/pulse/* "$work"/B/pulse/* "$work"/A.err "$work"/B.err 2>/dev/null; rmdir "$work"/A/pulse "$work"/B/pulse "$work"/A "$work"/B "$work" 2>/dev/null || true' EXIT
driver='
  unset NO_COLOR
  work=$1; bin=$2; shot=$3
  start() { XDG_STATE_HOME=$work/$1 LD_LIBRARY_PATH="${PULSE_APP_LD:-}" "$bin" --debug 2>"$work/$1.err" & eval "pid_$1=$!"; }
  ready() { for _ in $(seq 150); do grep -q "debug backend" "$work/$1.err" && break; sleep 0.2; done; sleep 3; }
  start A; ready A; wtype -s 400 -k Tab -k Return; sleep 2
  start B; ready B; wtype -s 400 -k Tab -k Tab -k Return; sleep 2
  kill -0 "$pid_A" && kill -0 "$pid_B" && echo "both alive: A=$pid_A B=$pid_B"
  grim "$shot"
  for _ in $(seq 10); do wtype -s 400 q; sleep 1.5; kill -0 "$pid_B" 2>/dev/null || break; done
  wait "$pid_B"; echo "B exit code: $?"
  for _ in $(seq 10); do wtype -s 400 q; sleep 1.5; kill -0 "$pid_A" 2>/dev/null || break; done
  kill "$pid_A" 2>/dev/null; wait "$pid_A"; echo "A exit code: $?"'
"$here/headless-cage.sh" bash -c "$driver" _ "$work" "$bin" "$shot" 2>/dev/null || true
for i in A B; do echo "--- $i stderr"; cat "$work/$i.err"; echo "--- $i ui.toml"; cat "$work/$i/pulse/ui.toml"; done
ea=$(grep -o 'expanded = .*' "$work/A/pulse/ui.toml"); eb=$(grep -o 'expanded = .*' "$work/B/pulse/ui.toml")
[ -n "$ea" ] && [ -n "$eb" ] && [ "$ea" != "$eb" ] || { echo "FAIL: the two instances did not save their own, different choices"; exit 1; }
echo "PASS: two instances ran together and each saved its own state (A: $ea, B: $eb)"
