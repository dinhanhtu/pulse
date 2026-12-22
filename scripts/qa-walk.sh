#!/usr/bin/env bash
# QA-021 / QA-022: one keyboard-only run of a front end under the private cage, then a restart.
# usage: qa-walk.sh <window|tui> <out-prefix>
# Run 1 folds a card, filters, renices one throwaway `sleep` and terminates another, switches
# the theme, then Tab and Return (window: Flat button; tui: Memory card), and quits with q. Run 2 starts again on the same state directory.
# Writes <out-prefix>-N-*.png, <out-prefix>-restart.png and prints PASS/FAIL lines; rc 1 on any FAIL.
# Environment: PULSE_BIN (default release build), PULSE_APP_LD (library path for `window`), FOOT_BIN not used.
# The run re-executes itself in a transient user scope named demo, so the walk's own processes sit under
# app.slice/demo.scope and the shots show that name instead of the unit of whatever started the script.
set -uo pipefail
if [ -z "${PULSE_WALK_SCOPE:-}" ] && command -v systemd-run >/dev/null; then
  exec env PULSE_WALK_SCOPE=1 systemd-run --user --scope --quiet --collect --unit=demo -- "$0" "$@"
fi
here=$(cd "$(dirname "$0")" && pwd)
front=${1:?window or tui}; out=${2:?output prefix}
bin=${PULSE_BIN:-$HOME/.cache/pulse-target/release/pulse}
work=$(mktemp -d /tmp/pulse-walk.XXXXXX)
state=$work/state; mkdir -p "$state"
fail=0
check() { if eval "$2"; then echo "PASS $1"; else echo "FAIL $1"; fail=1; fi; }

if pgrep -f 'sleep 777[12]' >/dev/null; then echo "FAIL a sleep 7771/7772 already exists"; exit 1; fi
sleep 7771 & renice_pid=$!
sleep 7772 & term_pid=$!
base=$(ps -o ni= -p "$renice_pid" | tr -d ' ')
# One Down per cgroup unit above the sleep (a search opens them all) and one for its own row:
# "0::/a/b/c" splits into 4 fields on "/", the first being "0::".
n=$(awk -F/ '{print NF}' "/proc/$renice_pid/cgroup")
downs=$(for _ in $(seq "$n"); do printf -- '-k Down '; done)
steps=$work/steps; sed "s|@OUT@|$out|; s|@DOWNS@|$downs|" "$here/qa-walk-$front.steps" >"$steps"

if [ "$front" = window ]; then
  "$here/term-drive.sh" window "$steps" env "XDG_STATE_HOME=$state" "$bin"
  quit_ok=$?
else
  "$here/term-drive.sh" kitty "$steps" env "XDG_STATE_HOME=$state" "$bin" tui
  quit_ok=$?
fi
echo "driver rc=$quit_ok"
after=$(ps -o ni= -p "$renice_pid" 2>/dev/null | tr -d ' ')
check "renice: nice $base -> ${after:-gone} (expected $((base + 5)))" '[ "$after" = "$((base + 5))" ]'
check "terminate: pid $term_pid is gone" '! kill -0 "$term_pid" 2>/dev/null'
check "the reniced process is still alive (Esc cancelled the first dialog, only Renice ran)" 'kill -0 "$renice_pid" 2>/dev/null'
if [ "$front" = window ]; then
  check "a group row folds from the keyboard: the shot after Return differs from the one before" '[ -s "$out-2a-group-row-focused.png" ] && ! cmp -s "$out-2a-group-row-focused.png" "$out-2b-group-opened-by-return.png"'
fi
toml=$state/pulse/ui.toml
check "state file written by the quit" '[ -s "$toml" ]'
echo "--- ui.toml after run 1"; cat "$toml" 2>/dev/null
cp "$toml" "$work/run1.toml" 2>/dev/null
check "only the state file was written under the state dir" '[ "$(find "$state" -type f | wc -l)" = 1 ]'

echo "- restart"
# The window's restart shot types a search that matches nothing, so the flat list it restored shows no host process.
if [ "$front" = window ]; then
  printf 'wait 8\nkeys -k slash\nwait 1\nkeys sleep -k space 7772\nkeys -k Return\nwait 3\nshot %s-restart.png\nkeys q\nwait 2\n' "$out" >"$work/restart"
else
  printf 'wait 8\nshot %s-restart.png\nkeys q\nwait 2\n' "$out" >"$work/restart"
fi
if [ "$front" = window ]; then
  "$here/term-drive.sh" window "$work/restart" env "XDG_STATE_HOME=$state" "$bin"
else
  "$here/term-drive.sh" kitty "$work/restart" env "XDG_STATE_HOME=$state" "$bin" tui
fi
check "restart left the same saved state" 'cmp -s "$toml" "$work/run1.toml"'
check "restart screenshot exists" '[ -s "$out-restart.png" ]'
kill "$renice_pid" "$term_pid" 2>/dev/null
wait 2>/dev/null
rm -f "$toml" "$work/run1.toml" "$steps" "$work/restart"; rmdir "$state/pulse" "$state" "$work" 2>/dev/null
exit $fail
