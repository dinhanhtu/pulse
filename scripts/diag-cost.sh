#!/usr/bin/env bash
# INFRA-003: wall cost of each "why slow" source on this machine, from a release build.
# Usage: scripts/diag-cost.sh [rounds]   (run it on an otherwise quiet machine; load is printed)
set -euo pipefail
cd "$(dirname "$0")/.."
echo "load1=$(cut -d' ' -f1 /proc/loadavg) cpu_pressure=$(head -1 /proc/pressure/cpu)"
cargo run --release -q -p pulse-core --example diag_cost -- --rounds "${1:-200}"
