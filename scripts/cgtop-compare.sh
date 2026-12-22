#!/usr/bin/env bash
# B-3 / TC-017: compare pulse-core's unit tree with systemd-cgls (pids per unit), systemd-cgtop (unit
# set and CPU %) over the same one-second window. Read-only. Exit 0 only if all three checks pass:
#
#  1. UNIT SET   pulse and cgtop list the same units, except the documented exclusions below.
#  2. MEMBERSHIP pulse and cgls list the same (unit, pid) pairs, within the churn allowance below.
#  3. CPU        every unit CPU is within TOL pp + 1% of its value in cgtop.
#
# Documented exclusions (everything else is a failure):
#  - only in cgtop: an EMPTY cgroup (no pid at or below it in cgls) of a mount, swap, socket or
#    slice unit. cgtop prints every cgroup including those that hold nothing; pulse lists units that
#    hold processes. The user-visible kind is the empty mount cgroup (dev-hugepages.mount ...); the
#    same holds for empty socket/swap cgroups and template slices on this host. A cgtop-only unit
#    that has a pid in cgls, or any other suffix, fails.
#  - only in pulse: exactly /system.slice/systemd-udevd.service/udev. cgls shows that child cgroup
#    with its pid and pulse lists it as a unit; cgtop does not print it.
#
# Zombies: cgls does not list them, pulse does (cgroup.procs holds a zombie until it is reaped). A
#  pulse-only pid that is a zombie NOW (/proc/<pid>/stat state Z) is excused; this is 7-8 pids on this
#  desktop, every run. KEEP saves the zombie pids found (file `zombies`) so FROM reproduces the same verdict.
#
# Churn allowance (pid pairs, after the zombies): CHURN_PCT percent of pulse's pairs, at least CHURN_MIN,
#  per side. The tools read at different instants (cgtop and probe run together for 2-3 s, cgls reads
#  after) and processes start and end continuously: measured 1-2 pulse-only and 1-2 cgls-only pairs of
#  about 390 on a quiet host (load 1.4-1.6), and up to 15 and 6 at load 35 (about 7 of the 15 were zombies). 2%
#  (7 of 390) with a floor of 5 passes a quiet host and fails a missing or foreign unit of that
#  size. Limit: a single wrong unit with fewer pids than the allowance passes this check; the
#  unit-set check and the exact kernel-counter test (live_units) cover that.
#
# Inputs: PROBE (built example), TOL (pp, default 2). KEEP=dir saves the raw captures (probe, cgtop,
# cgls) there; FROM=dir compares saved captures instead of running the tools (used to prove the
# failure paths with crafted input).
set -euo pipefail
cd "$(dirname "$0")/.."
TOL=${TOL:-2}
CHURN_PCT=${CHURN_PCT:-2}
CHURN_MIN=${CHURN_MIN:-5}
PULSE_ONLY_OK='/system.slice/systemd-udevd.service/udev'
CGTOP_ONLY_OK='\.(mount|swap|socket|slice)$'
PROBE=${PROBE:-${CARGO_TARGET_DIR:-target}/release/examples/probe}
tmp=$(mktemp -d "${TMPDIR:-/tmp}/pulse-cgtop.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
tab=$(printf '\t')

if [ -n "${FROM:-}" ]; then
  cp "$FROM/probe" "$FROM/cgtop" "$FROM/cgls" "$tmp/"
  if [ -f "$FROM/zombies" ]; then cp "$FROM/zombies" "$tmp/"; else : >"$tmp/zombies"; fi
else
  [ -x "$PROBE" ] || { echo "build first: cargo build --release -p pulse-core --example probe" >&2; exit 64; }
  # cgtop iteration 1 has no baseline. Its last block (3) paired with the probe's second cycle is the
  # best-aligned combination found: 3 runs each, max unit CPU diff 9.2 / 3.6 / 1.3 pp, against 14-229 pp
  # for the probe's third cycle and 33-220 pp for cgtop's second block (the host's load is bursty, so a
  # window offset of a few hundred ms shows). The kernel-counter test (live_units) stays authoritative.
  systemd-cgtop -b -n 3 -d 1 --depth=32 --order=path >"$tmp/cgtop" 2>/dev/null &
  "$PROBE" --cycles 2 --interval 1000 --cgroups >"$tmp/probe"
  wait
  systemd-cgls --no-pager >"$tmp/cgls" 2>/dev/null
fi

awk -F'\t' '/^\//{print $1"\t"$2}' "$tmp/probe" | sort >"$tmp/pulse.cpu"
awk -F'\t' '/^\//{n=split($5,a," "); for(i=1;i<=n;i++) print $1"\t"a[i]}' "$tmp/probe" | sort >"$tmp/pulse.pids"

# Last cgtop block only (batch mode prints no header; each block starts at the root row).
awk '$1=="/"{blk++} blk>=3 && NF>=3 {print $1"\t"$3}' "$tmp/cgtop" |
  sed 's|^\([^/]\)|/\1|' | sort >"$tmp/cgtop.cpu"

# cgls tree -> "path<TAB>pid": ASCII-fold the box characters, derive depth from the prefix.
sed 's/│/|/g; s/├/+/g; s/└/+/g; s/─/-/g' "$tmp/cgls" | awk '
  NR==1 {next}
  /^-\.slice/ {stack[0]=""; next}
  {
    match($0, /\+-/); d = (RSTART-1)/2 + 1
    name = substr($0, RSTART+2); sub(/ …$/, "", name)
    split(name, w, " ")
    if (w[1] ~ /^[0-9]+$/) { print (stack[d-1]==""?"/":stack[d-1]) "\t" w[1]; next }
    stack[d] = stack[d-1] "/" w[1]
  }' | sort >"$tmp/cgls.pids"

fail=0
bad() { echo "FAIL: $*"; fail=1; }

# 1. Unit set.
cut -f1 "$tmp/pulse.cpu" | sort -u | grep -vx '/' >"$tmp/pu" || true
cut -f1 "$tmp/cgtop.cpu" | sort -u | grep -vx '/' >"$tmp/cu" || true
echo "units pulse=$(wc -l <"$tmp/pu") cgtop=$(wc -l <"$tmp/cu")"
bad_pulse=$(comm -23 "$tmp/pu" "$tmp/cu" | grep -vxF "$PULSE_ONLY_OK" || true)
n_empty=0
bad_cgtop=""
while IFS= read -r u; do
  [ -n "$u" ] || continue
  if [[ $u =~ $CGTOP_ONLY_OK ]] && ! awk -F'\t' -v p="$u" '$1==p || index($1, p "/")==1 {f=1} END{exit !f}' "$tmp/cgls.pids"; then
    n_empty=$((n_empty + 1))
  else
    bad_cgtop+="$u"$'\n'
  fi
done < <(comm -13 "$tmp/pu" "$tmp/cu")
echo "units excluded: only_in_cgtop_empty=$n_empty only_in_pulse_udev=$(comm -23 "$tmp/pu" "$tmp/cu" | grep -cxF "$PULSE_ONLY_OK" || true)"
[ -z "$bad_pulse" ] || { bad "units only in pulse:"; echo "$bad_pulse" | head -8 | sed 's/^/  /'; }
[ -z "$bad_cgtop" ] || { bad "units only in cgtop that are not empty mount/swap/socket/slice cgroups:"; echo "$bad_cgtop" | head -8 | sed 's/^/  /'; }

# 2. Pid membership: sets per unit; churn between the reads is expected up to the allowance.
comm -23 "$tmp/pulse.pids" "$tmp/cgls.pids" >"$tmp/only_p"
if [ -z "${FROM:-}" ]; then
  : >"$tmp/zombies"
  while IFS=$'\t' read -r _ pid; do
    st=$(sed 's/.*) //' "/proc/$pid/stat" 2>/dev/null | cut -c1 || true)
    if [ "$st" = Z ]; then echo "$pid" >>"$tmp/zombies"; fi
  done <"$tmp/only_p"
  if [ -n "${KEEP:-}" ]; then mkdir -p "$KEEP" && cp "$tmp/probe" "$tmp/cgtop" "$tmp/cgls" "$tmp/zombies" "$KEEP/"; fi
fi
zombies=$(cut -f2 "$tmp/only_p" | grep -cxFf "$tmp/zombies" || true)
only_p=$(($(wc -l <"$tmp/only_p") - zombies))
only_l=$(comm -13 "$tmp/pulse.pids" "$tmp/cgls.pids" | wc -l)
pairs=$(wc -l <"$tmp/pulse.pids")
allow=$((pairs * CHURN_PCT / 100)); [ "$allow" -ge "$CHURN_MIN" ] || allow=$CHURN_MIN
echo "membership pairs pulse=$pairs cgls=$(wc -l <"$tmp/cgls.pids") only_pulse=$only_p (+$zombies zombies excused) only_cgls=$only_l allowed_per_side=$allow"
if [ "$only_p" -gt "$allow" ] || [ "$only_l" -gt "$allow" ]; then
  bad "pid membership differs by more than $allow pairs per side"
  { comm -23 "$tmp/pulse.pids" "$tmp/cgls.pids" | head -4 | sed 's/^/  only pulse: /'
    comm -13 "$tmp/pulse.pids" "$tmp/cgls.pids" | head -4 | sed 's/^/  only cgls:  /'; } || true
fi
[ "$pairs" -gt 0 ] || bad "pulse listed no pid at all"

# 3. CPU: join on path, ignore the root (cgtop's root is /proc/stat, pulse sums processes).
cpu_rc=0
join -t "$tab" "$tmp/pulse.cpu" "$tmp/cgtop.cpu" | grep -v '^/	' |
  awk -F'\t' -v tol="$TOL" '$3 ~ /^[0-9.]+$/ { d=$2-$3; if (d<0) d=-d; n++; if (d>max) {max=d; at=$1}; if ($3>=50 && d/$3>rel) rel=d/$3; if (d>tol+0.01*$3) { bad++; printf "  over: %s pulse=%s cgtop=%s\n", $1, $2, $3 } }
    END { printf "cpu compared=%d max_diff=%.2fpp (%s) max_relative_for_units_over_50pp=%.1f%% over_tol(%s pp + 1%%)=%d\n", n, max, at, rel*100, tol, bad; exit (bad>0 || n==0) }' || cpu_rc=1
[ "$cpu_rc" -eq 0 ] || bad "unit CPU outside $TOL pp + 1% (or nothing to compare)"

if [ "$fail" -eq 0 ]; then echo "PASS: unit set, membership and CPU agree"; else echo "FAILED"; fi
exit "$fail"
