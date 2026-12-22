#!/usr/bin/env bash
# Own CPU time of one process over a window, from /proc/<pid>/stat deltas (utime+stime, field 14+15),
# not system load, so other work on the host does not change the result.
# usage: idle-cpu.sh <pid> [seconds=60] [limit_percent=1.0]
set -euo pipefail
pid=${1:?usage: idle-cpu.sh <pid> [seconds] [limit_percent]}
secs=${2:-60}
limit=${3:-1.0}
hz=$(getconf CLK_TCK)

# comm may contain spaces and parentheses, so cut after the last ')'.
ticks() { sed 's/^.*) //' "/proc/$1/stat" | awk '{print $12 + $13}'; }
ctx() { awk '/voluntary_ctxt_switches/ {s += $2} END {print s}' "/proc/$1/status"; }
psi() { awk '/^some/ {print $2}' /proc/pressure/cpu; }
snapshot() { echo "load=$(cut -d' ' -f1-3 /proc/loadavg) cpu_pressure_some_${1}=$(psi)"; }

t0=$(ticks "$pid"); c0=$(ctx "$pid"); w0=$(date +%s.%N)
echo "start: $(snapshot start)"
sleep "$secs"
t1=$(ticks "$pid"); c1=$(ctx "$pid"); w1=$(date +%s.%N)
echo "end:   $(snapshot end)"

awk -v t0="$t0" -v t1="$t1" -v w0="$w0" -v w1="$w1" -v hz="$hz" -v c0="$c0" -v c1="$c1" -v limit="$limit" '
BEGIN {
  wall = w1 - w0; cpu = (t1 - t0) / hz; pct = 100 * cpu / wall
  printf "pid=%s window=%.1fs cpu=%.3fs ticks=%d percent=%.3f ctx_switches_per_s=%.1f\n", "'"$pid"'", wall, cpu, t1 - t0, pct, (c1 - c0) / wall
  if (pct > limit) { printf "FAIL: %.3f%% is above %.1f%%\n", pct, limit; exit 1 }
  print "PASS"
}'
