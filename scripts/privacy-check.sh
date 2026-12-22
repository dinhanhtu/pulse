#!/usr/bin/env bash
# Check one `strace -f -y` trace of pulse against FR-036 (see privacy-strace.sh).
# usage: privacy-check.sh <strace-log> <state-file ui.toml> <allow-file>
# PRIVACY_EXPECT_NO_STATE=1: a run (pulse explain) that must NOT write the state file; writing it is the violation.
# Exit 0 clean, 1 violation. Prints a summary and every violating line.
set -euo pipefail
log=${1:?strace log} ui=${2:?path of ui.toml} allow=${3:?allow file}
dir=$(dirname "$ui")

awk -v ui="$ui" -v dir="$dir" -v allow="$allow" -v nostate="${PRIVACY_EXPECT_NO_STATE:-0}" '
function rx(glob,   s) {   # allow-file glob -> anchored regex; * is one path segment, a trailing slash is a directory prefix
  s = glob; gsub(/[][().+?^$|{}\\]/, "\\\\&", s); gsub(/\*/, "[^/]*", s); return (s ~ /\/$/) ? "^" substr(s, 1, length(s) - 1) "(/|$)" : "^" s "$"
}
function listed(path, kind,   i) {
  for (i = 1; i <= n[kind]; i++) if (path ~ pat[kind, i]) return 1
  return 0
}
function bad(msg) { viol++; if (!(msg in vseen)) { print "VIOLATION: " msg " :: " substr(line, 1, 160); order[++nv] = msg } vseen[msg]++ }
function group(p,   a, k) {   # report key: /proc/PID/x, /nix/store collapsed, others cut after 4 segments
  if (p ~ /^\/proc\/[0-9]+\//) { sub(/^\/proc\/[0-9]+\//, "/proc/PID/", p); sub(/\/[0-9]+\//, "/N/", p); return p }
  if (p ~ /^\/nix\/store\//) return "/nix/store/"
  k = split(p, a, "/"); return (k > 5) ? "/" a[2] "/" a[3] "/" a[4] "/" a[5] "/..." : p
}
function absolute(p, dirfd) {
  if (p ~ /^\//) return p
  if (dirfd != "") return dirfd "/" p
  return ""
}
BEGIN {
  while ((getline l < allow) > 0) {
    sub(/[ \t]*#.*/, "", l); gsub(/^[ \t]+|[ \t]+$/, "", l)
    if (l ~ /^\[.*\]$/) { sect = substr(l, 2, length(l) - 2); continue }
    if (l != "") { n[sect]++; pat[sect, n[sect]] = rx(l) }
  }
}
{
  line = $0; sub(/^[0-9]+ +/, "", line)           # -f prefixes the pid
  pid = $1
  if (line ~ /^(\+\+\+|---)/) next
  if (line ~ /<unfinished \.\.\.>$/) { sub(/ *<unfinished \.\.\.>$/, "", line); pend[pid] = line; next }
  if (line ~ /^<\.\.\. [a-z0-9_]+ resumed>/) { sub(/^<\.\.\. [a-z0-9_]+ resumed>/, "", line); line = pend[pid] line; delete pend[pid] }
  sys = line; sub(/\(.*/, "", sys)
  ret = ""; if (match(line, / = -?[0-9a-fx?]+/)) ret = substr(line, RSTART + 3, RLENGTH - 3)
  ok = (ret !~ /^-/)
  calls[sys]++
  if (sys ~ /^(socket|socketpair)$/) {
    fam = line; sub(/^[a-z]+\(/, "", fam); sub(/,.*/, "", fam); fams[fam]++
    if (fam != "AF_UNIX" && fam != "AF_LOCAL" && fam != "AF_NETLINK") bad("socket family " fam)
  } else if (sys ~ /^(connect|bind|sendto|sendmsg|accept|accept4|recvfrom)$/) {
    if (line ~ /sa_family=AF_(INET6?|PACKET)/) bad(sys " on an internet socket")
  } else if (sys ~ /^(openat|openat2|open|creat)$/) {
    body = line; sub(/^[a-z0-9]+\(/, "", body)
    dfd = ""
    if (sys != "open" && sys != "creat") {
      if (match(body, /^AT_FDCWD(<[^>]*>)?, /)) { dfd = substr(body, 9, RLENGTH - 10); gsub(/^<|>$/, "", dfd); body = substr(body, RLENGTH + 1) }
      else if (match(body, /^[0-9]+<[^>]*>, /)) { dfd = substr(body, RSTART, RLENGTH); sub(/^[0-9]+</, "", dfd); sub(/>, $/, "", dfd); sub(/^[0-9]+<[^>]*>, /, "", body) }
    }
    if (body !~ /^"/) next
    p = body; sub(/^"/, "", p); sub(/".*/, "", p)
    ap = absolute(p, dfd)
    flags = body; sub(/^"[^"]*", /, "", flags); sub(/[,)].*/, "", flags)
    if (sys == "creat" || flags ~ /O_(WRONLY|RDWR|CREAT|TRUNC|APPEND)/) {
      writes++
      if (ap == "") { bad("write open with unresolved relative path " p); next }
      if (ap == ui || ap ~ ("^" dir "/\\.ui\\.toml\\.[0-9]+\\.tmp$")) { wrote[ap]++; next }
      if (flags !~ /O_(CREAT|TRUNC|APPEND)/ && listed(ap, "write-device")) { devs[ap]++; next }
      bad("file opened for writing or creation: " ap)
    } else if (ok) {
      reads++
      if (ap == "") { bad("read open with unresolved relative path " p); next }
      if (!listed(ap, "read")) bad("read outside the allowed paths: " ap)
      else seen[group(ap)]++
    }
  } else if (sys ~ /^(rename|renameat|renameat2|link|linkat|symlink|symlinkat|unlink|unlinkat|mkdir|mkdirat|truncate|mknod|mknodat|chmod|fchmodat)$/) {
    body = line; sub(/^[a-z0-9]+\(/, "", body)
    gsub(/[0-9]+<[^>]*>, /, "", body); gsub(/AT_FDCWD(<[^>]*>)?, /, "", body)
    m = body; npath = 0
    while (match(m, /"[^"]*"/)) { npath++; paths[npath] = substr(m, RSTART + 1, RLENGTH - 2); m = substr(m, RSTART + RLENGTH) }
    for (i = 1; i <= npath; i++) {
      q = paths[i]
      if (sys ~ /^rename/ && q == ui) renamed = 1
      if (q == ui || q == dir || q ~ ("^" dir "/\\.ui\\.toml\\.[0-9]+\\.tmp$") || (sys ~ /^mkdir/ && index(dir "/", q "/") == 1)) { fsops[sys " " q]++; continue }
      bad(sys " on " q)
    }
  }
}
END {
  printf "network: socket families seen:"
  for (f in fams) printf " %s=%d", f, fams[f]
  printf "%s\n", (length(fams) ? "" : " none")
  printf "reads: %d successful opens, %d distinct allowed groups\n", reads, length(seen)
  for (s in seen) printf "  read %-60s %d\n", s, seen[s] | "sort -k3 -n -r | head -25"
  close("sort -k3 -n -r | head -25")
  printf "writes: %d open(s) for writing\n", writes
  for (w in wrote) printf "  state file path: %s (%d)\n", w, wrote[w]
  for (d in devs) printf "  device opened read-write (never created): %s (%d)\n", d, devs[d]
  for (o in fsops) printf "  fs op on the state path: %s (%d)\n", o, fsops[o]
  for (i = 1; i <= nv; i++) if (vseen[order[i]] > 1) printf "  (%s seen %d times)\n", order[i], vseen[order[i]]
  if (nostate) { if (renamed || length(wrote)) { viol++; print "VIOLATION: the state file was written by a run that must not write it" } }
  else if (!renamed) { viol++; print "VIOLATION: no write of ui.toml seen, so the \"only ui.toml is written\" check proved nothing (the key press did not reach pulse?)" }
  if (viol) { printf "RESULT: FAIL, %d violation(s)\n", viol; exit 1 }
  printf "RESULT: PASS (no internet socket, no read outside the allow-list, no write except ui.toml)\n"
}' "$log"
