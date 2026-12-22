#!/usr/bin/env bash
# Start a GUI binary (or, with --term, the terminal front end in a terminal) inside the headless cage
# compositor and measure its idle CPU.
# usage: idle-run.sh [--folded | --expand CARD] [--term kitty] [--shot PREFIX] <settle-secs> <measure-secs> <binary> [binary args...]
#   --folded       private empty state dir: every card folded (the spec definition of idle)
#   --expand CARD  private state dir whose ui.toml opens that card (e.g. why), so the open cost is measured
#   --term kitty   run the binary inside kitty and measure the binary, not kitty (for `pulse tui`)
#   --shot PREFIX  grim screenshots PREFIX-start.png and PREFIX-end.png of the private output, to prove the state
# PULSE_APP_LD is the LD_LIBRARY_PATH for the app only (not for cage), e.g. the dev shell's.
# Output: the idle-cpu.sh report on stdout, the app's own stderr in $PULSE_APP_LOG.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
state="" term="" shot=""
while [[ ${1:-} == --* ]]; do
  case $1 in
    --folded) state=empty; shift ;;
    --expand) state=$2; shift 2 ;;
    --term) term=$2; shift 2 ;;
    --shot) shot=$2; shift 2 ;;
    *) echo "unknown option $1" >&2; exit 64 ;;
  esac
done
settle=$1 secs=$2
shift 2
export PULSE_APP_LOG=${PULSE_APP_LOG:-/tmp/pulse-app.log}
export PULSE_IDLE_TERM=$term PULSE_IDLE_SHOT=$shot
if [ -n "$state" ]; then
  sdir=$(mktemp -d /tmp/pulse-idle-state.XXXXXX)
  trap 'rm -rf "$sdir"' EXIT
  mkdir -p "$sdir/pulse"
  [ "$state" = empty ] || printf 'version = 1\nexpanded = ["%s"]\n' "$state" >"$sdir/pulse/ui.toml"
  export XDG_STATE_HOME=$sdir
fi
"$here/headless-cage.sh" bash -c '
  if [ "$PULSE_IDLE_TERM" = kitty ]; then
    unset NO_COLOR LD_LIBRARY_PATH
    kitty --config NONE "$@" 2>"$PULSE_APP_LOG" &
    host=$!
    pid=""
    for _ in $(seq 1 40); do # a loaded host can take many seconds to start the child
      sleep 0.5
      # kitty also has a kitten helper child
      pid=$(pgrep -P "$host" -f -- "^$1( |\$)" | head -1) && [ -n "$pid" ] && break
    done
  else
    LD_LIBRARY_PATH="${PULSE_APP_LD:-}" "$@" 2>"$PULSE_APP_LOG" &
    pid=$!
    host=$pid
  fi
  sleep "'"$settle"'"
  [ -n "$PULSE_IDLE_SHOT" ] && grim "$PULSE_IDLE_SHOT-start.png"
  "'"$here"'/idle-cpu.sh" "$pid" "'"$secs"'" || rc=$?
  [ -n "$PULSE_IDLE_SHOT" ] && grim "$PULSE_IDLE_SHOT-end.png"
  kill "$host" 2>/dev/null || true
  exit "${rc:-0}"
' _ "$@"
