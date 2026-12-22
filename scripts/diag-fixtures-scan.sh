#!/usr/bin/env bash
# Fails when a fixture tree holds anything that looks like host data: a /home path, this user's or
# this host's name, an e-mail address, a UUID or an IPv4 address (task PLS-WHY-INFRA-002).
# usage: diag-fixtures-scan.sh <dir>...
set -euo pipefail
[ $# -ge 1 ] || { echo "usage: $0 <dir>..." >&2; exit 64; }
me=$(id -un); host=$(hostname)
bad=0
for dir in "$@"; do
  while IFS= read -r hit; do echo "PRIVACY: $hit"; bad=1; done < <(
    grep -rEIn -e '/home/|/Users/' \
      -e '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[a-z]{2,}' \
      -e '[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}' \
      -e '\b([0-9]{1,3}\.){3}[0-9]{1,3}\b' \
      -e "\\b(${me}|${host})\\b" "$dir" || true)
  # file and directory names too
  while IFS= read -r name; do echo "PRIVACY: path $name"; bad=1; done < <(
    find "$dir" -iname "*${me}*" -o -iname "*${host}*" | grep -v '^$' || true)
done
[ "$bad" -eq 0 ] && echo "fixture privacy scan clean: $*"
exit "$bad"
