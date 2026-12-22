#!/usr/bin/env bash
# Run the idle-CPU mitigation ladder for the egui spike, one 60 s measurement per step.
# usage: idle-ladder.sh <binary> [step ...]   steps: base a b c d e (default: base a b c d)
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
bin=$1
shift
steps=${*:-base a b c d}
for step in $steps; do
  case $step in
    base) flags="--ease-ms 350" ;;
    a) flags="--ease-ms 250" ;;
    b) flags="--ease-ms 250 --cap-fps 30" ;;
    c) flags="--ease-ms 250 --cap-fps 30 --step-collapsed" ;;
    d) flags="--ease-ms 0" ;;
    e) flags="--ease-ms 250 --cap-fps 15" ;;
    *) echo "unknown step $step" >&2; exit 64 ;;
  esac
  echo "== step $step: $flags"
  # shellcheck disable=SC2086
  PULSE_APP_LOG=/tmp/pulse-app-$step.log "$here/idle-run.sh" 10 60 "$bin" $flags 2>&1 | grep -E "^(start|end|pid|PASS|FAIL)"
  grep passes_per_s "/tmp/pulse-app-$step.log" | tail -3
done
