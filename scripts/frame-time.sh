#!/usr/bin/env bash
# Prints the frame statistics of the last `pulse: debug frames ...` line of a `pulse --debug` log
# (the window writes it when it closes; format in README.md "--debug output"), and fails when the
# p99 frame time is over 1.25 x the 60 Hz interval or more than 1 frame was dropped (SC-003).
# usage: frame-time.sh <log>
set -euo pipefail
log=${1:?usage: frame-time.sh <log>}
line=$(grep '^pulse: debug frames drawn=' "$log" | tail -n 1 || true)
[ -n "$line" ] || { echo "no 'pulse: debug frames' line in $log" >&2; exit 1; }
echo "$line" | tr ' ' '\n' | awk -F= '
  NF == 2 { v[$1] = $2 }
  END {
    printf "drawn=%s measured=%s p50_ms=%s p99_ms=%s max_ms=%s dropped=%s\n", v["drawn"], v["measured"], v["p50_ms"], v["p99_ms"], v["max_ms"], v["dropped"]
    limit = 1.25 * 1000 / 60
    if (v["p99_ms"] + 0 > limit || v["dropped"] + 0 > 1) { printf "FAIL: limit p99 <= %.1f ms and dropped <= 1\n", limit; exit 1 }
    print "ok"
  }'
