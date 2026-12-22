#!/usr/bin/env bash
# QA-018 / TC-036 / SC-008: what does pulse itself touch? Runs one front end under strace inside the
# private headless cage, then checks the trace against FR-036:
#   1. no AF_INET / AF_INET6 (or any non-local) socket, bind or connect,
#   2. no file opened for reading outside the allowed paths (scripts/privacy-allow.txt),
#   3. no file created, written, renamed, linked or removed except the state file ui.toml
#      (written as .ui.toml.<pid>.tmp in the same directory, then renamed over ui.toml).
# strace wraps only pulse (never the compositor or the terminal).
#   explain mode (QA-014): one `pulse explain --yes` against the fake runtime of pulse-explain's tests, without a
#   compositor; it additionally requires that explain.toml is opened read-only and that nothing at all is created.
#   The fake runtime's own shell is in the trace (strace -f), so its few reads are in the allow file too.
# usage: privacy-strace.sh <window|tui|explain> [seconds=60] [--inject net|read|write]
# Environment: PULSE_BIN (default: $CARGO_TARGET_DIR/release/pulse; explain mode needs a build with
# `--features explain`), PULSE_APP_LD (LD_LIBRARY_PATH for
# the window only), PULSE_PRIVACY_LOG (keeps the raw trace there; default a temp file removed on exit).
# --inject adds a deliberate violation through a wrapper that runs before pulse under the same strace, to
# show the check fails (exit 1) when pulse would do it. Exit: 0 clean, 1 violation, 2 setup problem.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
mode=${1:?usage: privacy-strace.sh <window|tui|explain> [seconds] [--inject net|read|write]}
secs=${2:-60}
inject=none
[ "${3:-}" = "--inject" ] && inject=${4:?--inject needs net, read or write}
case "$mode" in window | tui | explain) ;; *) echo "mode must be window, tui or explain" >&2; exit 2 ;; esac
bin=${PULSE_BIN:-${CARGO_TARGET_DIR:-$here/../target}/release/pulse}
[ -x "$bin" ] || { echo "no binary at $bin (cargo build --release -p pulse)" >&2; exit 2; }
command -v strace >/dev/null || { echo "strace not found" >&2; exit 2; }

allow="$here/privacy-allow.txt"
work=$(mktemp -d /tmp/pulse-privacy.XXXXXX)
trap 'rm -f "$work"/state/pulse/* "$work"/config/pulse/* "$work"/*.sh "$work"/injected-read "$work"/injected-write "$work"/strace.log "$work"/allow.txt "$work"/allow-explain.txt 2>/dev/null; rmdir "$work"/state/pulse "$work"/state "$work"/config/pulse "$work"/config "$work" 2>/dev/null || true' EXIT
mkdir -p "$work/state/pulse"
log=${PULSE_PRIVACY_LOG:-$work/strace.log}
ui="$work/state/pulse/ui.toml"
# The Processes panel (the one part that reads many /proc files) and the Why card (the diagnostic
# sampler) start open so that both are in the trace.
printf 'expanded = ["processes", "why"]\n' >"$ui"
: >"$work/injected-read"

# The traced command: pulse, or a wrapper that first does the injected thing and then execs pulse.
# Only the strace-visible pre-step differs; pulse itself is unchanged.
case "$inject" in
  none) pre=: ;;
  net) pre='exec 3<>/dev/tcp/127.0.0.1/9 || true' ;;
  read) pre="read -r _ <'$work/injected-read' || true" ;;
  write) pre="echo x >'$work/injected-write'" ;;
  *) echo "unknown injection: $inject" >&2; exit 2 ;;
esac
wrap=()
if [ "$inject" != none ]; then
  printf '#!/usr/bin/env bash\n%s\nexec "$@"\n' "$pre" >"$work/wrap.sh"
  chmod 700 "$work/wrap.sh"
  wrap=("$work/wrap.sh")
  # The wrapper is a bash that reads its own script and talks to the tty: those are not pulse's, so they are allowed for this run only.
  { cat "$here/privacy-allow.txt"; printf '\n[read]\n%s\n[write-device]\n/dev/null\n/dev/tty\n' "$work/wrap.sh"; } >"$work/allow.txt"
  allow="$work/allow.txt"
fi

# -y resolves directory fds so relative openat paths are checked as absolute ones.
trace=socket,socketpair,connect,bind,accept,accept4,listen,openat,openat2,open,creat,rename,renameat,renameat2,link,linkat,symlink,symlinkat
trace=$trace,unlink,unlinkat,mkdir,mkdirat,truncate,mknod,mknodat,chmod,fchmodat
args=(env XDG_STATE_HOME="$work/state" strace -f -y -s 400 -o "$log" -e "trace=$trace"
  "${wrap[@]}" "$bin")
[ "$mode" = tui ] && args+=(tui)

if [ "$mode" = explain ]; then
  mkdir -p "$work/config/pulse"
  cfgfile="$work/config/pulse/explain.toml"
  printf '[runtime]\nkind = "custom"\ncommand = "%s"\nargs = ["ok", "{prompt}"]\n' \
    "$here/../crates/pulse-explain/tests/fake-runtime.sh" >"$cfgfile"
  rm -f "$ui" # explain never touches the state file, so none may exist to be mistaken for it
  out=$(env XDG_STATE_HOME="$work/state" XDG_CONFIG_HOME="$work/config" strace -f -y -s 400 -o "$log" \
    -e "trace=$trace" "${wrap[@]}" "$bin" explain --yes --window 4 2>/dev/null) || true
  echo "privacy-strace: explain, inject=$inject"
  [ -s "$log" ] || { echo "FAIL: empty trace (pulse did not start under strace)" >&2; exit 2; }
  case "$out" in *"The disk is busy"*) ;; *) echo "FAIL: the explain run did not produce its text" >&2; exit 2 ;; esac
  opens=$(grep -c 'explain\.toml' "$log" || true)
  [ "$opens" -ge 1 ] || { echo "FAIL: explain.toml was never opened" >&2; exit 1; }
  if grep 'explain\.toml' "$log" | grep -E 'O_(WRONLY|RDWR|CREAT|TRUNC|APPEND)'; then
    echo "FAIL: explain.toml was opened for writing" >&2
    exit 1
  fi
  echo "explain.toml: $opens read-only open(s)"
  # Only the fake runtime's own reads are added: its script, and the failed /dev/tty open its shell tries.
  { cat "$allow"; printf '\n[read]\n%s\n[write-device]\n/dev/tty\n' "$here/../crates/pulse-explain/tests/fake-runtime.sh"; } >"$work/allow-explain.txt"
  PRIVACY_EXPECT_NO_STATE=1 "$here/privacy-check.sh" "$log" "$ui" "$work/allow-explain.txt"
  exit
fi

# After 10 s one change is made by keyboard (Tab to the first card, Enter to expand it) so that the
# state file is really written during the run; without a change pulse writes nothing.
driver='
  unset NO_COLOR
  if [ "$1" = tui ]; then
    shift; unset LD_LIBRARY_PATH; kitty --config NONE "$@" &
  else
    shift; LD_LIBRARY_PATH="${PULSE_APP_LD:-}" "$@" &
  fi
  app=$!
  sleep 10; wtype -k Tab -k Return
  sleep "$PULSE_SECS"
  wtype q
  for _ in $(seq 50); do kill -0 "$app" 2>/dev/null || break; sleep 0.2; done
  kill "$app" 2>/dev/null; wait "$app" 2>/dev/null; true'
PULSE_SECS=$secs "$here/headless-cage.sh" bash -c "$driver" _ "$mode" "${args[@]}" || true

report() { echo "privacy-strace: $mode, ${secs}s after the key press, inject=$inject"; }
report
[ -s "$log" ] || { echo "FAIL: empty trace (pulse did not start under strace)" >&2; exit 2; }
"$here/privacy-check.sh" "$log" "$ui" "$allow"
