#!/usr/bin/env bash
# Copies real kernel files into parser-test fixtures. Only process names are kept: cmdline and
# environ are never read, and the user name and host name are replaced so fixtures can be shared.
#
# The capture is of THIS machine, so it is not publishable as is. After a recapture, generalise by
# hand before committing: the NIC names in proc/net/dev and sys/class/net, the disk and partition
# names and counters in proc/diskstats, proc/self/mountinfo (devices, mount points, subvolumes) and
# sys/fs/btrfs, the chip names in sys/class/hwmon/*/name, and any pid, unit name or uid that is
# not a placeholder. The committed fixtures use eth0, wlan0, br0, tun0, sda* and round counters.
# scripts/diag-fixtures-scan.sh checks part of this.
set -euo pipefail
cd "$(dirname "$0")/.."
out=crates/pulse-core/tests/fixtures
rm -rf "$out"
mkdir -p "$out/proc/1" "$out/proc/self" "$out/proc/net" "$out/cgroup"

scrub() { sed -e "s/$(id -un)/user/g" -e "s/$(hostname)/host/g"; }
grab() { # source dest
  # some sysfs files fail with ENODEV on read (battery power_now while idle): skip those
  if [ -r "$1" ] && scrub <"$1" >"$2" 2>/dev/null; then :; else rm -f "$2"; echo "skip (unreadable): $1" >&2; fi
}

for f in stat meminfo diskstats uptime loadavg pressure/cpu; do
  mkdir -p "$out/proc/$(dirname "$f")"
  grab "/proc/$f" "$out/proc/$f"
done
grab /proc/net/dev "$out/proc/net/dev"

for pid in 1 self; do
  for f in stat statm status cgroup; do
    grab "/proc/$pid/$f" "$out/proc/$pid/$f"
  done
done
grab /proc/self/mountinfo "$out/proc/self/mountinfo"

# cgroup v2 accounting files for the unit this script runs in, the same source as systemd-cgtop.
cg=$(sed -n 's/^0:://p' /proc/self/cgroup)
for f in cpu.stat memory.current memory.max pids.current; do
  grab "/sys/fs/cgroup$cg/$f" "$out/cgroup/$f"
done
printf '%s\n' "$cg" | scrub >"$out/cgroup/path"

# sysfs: hwmon temperatures, batteries, the amdgpu busy counter, cpufreq, link state and btrfs
# members. Only the files the sampler reads are copied, under the same relative paths.
sys=$out/sys
for d in /sys/class/hwmon/hwmon*; do
  n=$(basename "$d")
  for f in "$d"/name "$d"/temp*_input "$d"/temp*_label; do
    if [ -r "$f" ]; then mkdir -p "$sys/class/hwmon/$n"; grab "$f" "$sys/class/hwmon/$n/$(basename "$f")"; fi
  done
done
for d in /sys/class/power_supply/BAT*; do
  [ -d "$d" ] || continue
  n=$(basename "$d")
  for f in type status capacity energy_now energy_full power_now charge_now charge_full current_now voltage_now; do
    mkdir -p "$sys/class/power_supply/$n"; grab "$d/$f" "$sys/class/power_supply/$n/$f"
  done
done
for d in /sys/class/drm/card?/device; do
  [ -r "$d/gpu_busy_percent" ] || continue
  c=$(basename "$(dirname "$d")")
  mkdir -p "$sys/class/drm/$c/device"; grab "$d/gpu_busy_percent" "$sys/class/drm/$c/device/gpu_busy_percent"
done
for d in /sys/devices/system/cpu/cpu[0-9]*; do
  n=$(basename "$d")
  [ -r "$d/cpufreq/scaling_cur_freq" ] || continue
  mkdir -p "$sys/devices/system/cpu/$n/cpufreq"
  grab "$d/cpufreq/scaling_cur_freq" "$sys/devices/system/cpu/$n/cpufreq/scaling_cur_freq"
done
for d in /sys/class/net/*; do
  n=$(basename "$d")
  mkdir -p "$sys/class/net/$n"; grab "$d/operstate" "$sys/class/net/$n/operstate"
done
for d in /sys/fs/btrfs/*-*/devices/*; do # member names only, so the files are empty
  [ -e "$d" ] || continue
  u=$(basename "$(dirname "$(dirname "$d")")")
  mkdir -p "$sys/fs/btrfs/$u/devices"; : >"$sys/fs/btrfs/$u/devices/$(basename "$d")"
done

find "$out" -type f | sort
