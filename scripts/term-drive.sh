#!/usr/bin/env bash
# Drive one terminal running a command, inside the private headless cage compositor (QA-016).
# usage: term-drive.sh <kitty|ghostty|foot|window> "<steps>" <command> [args...]
# steps: wait N / keys <wtype args> / shot <png> / mode WxH, one per line in a file (keeps the typed text out of the process list) or joined by semicolons
# (`mode` resizes the compositor output, which resizes the fullscreen terminal window.)
# Environment: NO_COLOR and LD_LIBRARY_PATH are unset for the terminal; FOOT_BIN overrides foot; PULSE_APP_LD is the library path of `window`.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
term=$1; steps=$2; shift 2
exec "$here/headless-cage.sh" bash -c '
  term=$1; steps=$2; shift 2
  unset NO_COLOR LD_LIBRARY_PATH
  case "$term" in
    kitty) kitty --config NONE "$@" & ;;
    ghostty) ghostty --gtk-single-instance=false -e "$@" & ;;
    foot) "${FOOT_BIN:-foot}" "$@" & ;;
    window) LD_LIBRARY_PATH="${PULSE_APP_LD:-}" "$@" & ;; # the pulse window itself, not a terminal; PULSE_APP_LD is the dev shell library path
  esac
  pid=$!
  out=$(wlr-randr | head -1 | cut -d" " -f1)
  [ -f "$steps" ] && steps=$(tr "\n" ";" <"$steps")
  IFS=";" read -ra list <<<"$steps"
  for s in "${list[@]}"; do
    s=${s# }; cmd=${s%% *}; arg=${s#* }
    case "$cmd" in
      wait) sleep "$arg" ;;
      keys) wtype -s 400 $arg ;; # the first key of a fresh virtual keyboard is lost without the pause
      shot) grim "$arg" ;;
      mode) wlr-randr --output "$out" --custom-mode "$arg" ;;
    esac
  done
  kill "$pid" 2>/dev/null || true
' _ "$term" "$steps" "$@"
