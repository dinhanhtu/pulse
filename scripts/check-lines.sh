#!/usr/bin/env bash
# Constitution: source files stay at or under 200 lines so each file has one reason to change.
set -euo pipefail
cd "$(dirname "$0")/.."
limit=${PULSE_MAX_LINES:-200}
fail=0
while IFS= read -r f; do
  n=$(wc -l <"$f")
  if [ "$n" -gt "$limit" ]; then
    echo "too long: $f has $n lines (limit $limit)"
    fail=1
  fi
done < <(find crates -name '*.rs' -not -path '*/target/*' | sort)
[ "$fail" -eq 0 ] && echo "ok: every .rs file is at most $limit lines"
exit "$fail"
