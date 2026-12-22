#!/usr/bin/env bash
# QA-006 / TC-008: the CPU history must agree with the kernel's own counters while a known load runs.
# Pins `yes` to one core for the window, runs the sampler (core probe example) and compares the
# history's mean total CPU with the busy share the probe itself computes from /proc/stat over the
# same cycles. Tolerance is 2 percentage points on the mean (SC-005).
# usage: history-vs-proc.sh [seconds=30] [cpu=last online core] [tolerance_points=2]
set -euo pipefail
secs=${1:-30}
cpu=${2:-$(( $(nproc --all) - 1 ))}
tol=${3:-2}
cd "$(dirname "$0")/.."

probe=${PULSE_PROBE:-${CARGO_TARGET_DIR:-target}/release/examples/probe}
[ -x "$probe" ] || cargo build --release -p pulse-core --example probe
[ -x "$probe" ] || { echo "probe not found at $probe (set PULSE_PROBE)"; exit 2; }
command -v taskset >/dev/null || { echo "taskset is required"; exit 2; }

echo "host: load=$(cut -d' ' -f1-3 /proc/loadavg) cores=$(nproc --all) pinned_core=$cpu window=${secs}s"
taskset -c "$cpu" yes >/dev/null &
load_pid=$!
trap 'kill "$load_pid" 2>/dev/null || true' EXIT
sleep 1
out=$("$probe" --history-check --cycles "$secs" --interval 1000)
echo "$out"
kill "$load_pid" 2>/dev/null || true

# The pinned core alone adds 100/cores points, so a sampler that missed it would show here too.
awk -v tol="$tol" -v cores="$(nproc --all)" '
{ for (i = 1; i <= NF; i++) { split($i, kv, "="); v[kv[1]] = kv[2] } }
END {
  printf "pinned load adds %.2f points of total CPU\n", 100 / cores
  if (v["mean_diff"] > tol) { printf "FAIL: history is %.2f points from /proc/stat (limit %s)\n", v["mean_diff"], tol; exit 1 }
  printf "PASS: history within %.2f points of /proc/stat (limit %s); worst single cycle %.2f\n", v["mean_diff"], tol, v["worst_cycle_diff"]
}' <<<"$out"
