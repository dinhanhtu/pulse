#!/usr/bin/env bash
# Writes the generic diagnostic fixtures (feature 002) under crates/pulse-core/tests/fixtures/diag/.
# Nothing is captured from the host: every file is written here with invented names and numbers, so
# no host, user, unit, pid or device name can leak into the repository. Real kernel file formats.
# usage: make-diag-fixtures.sh            (rewrites the fixtures, then scans them: diag-fixtures-scan.sh)
set -euo pipefail
cd "$(dirname "$0")/.."
out=crates/pulse-core/tests/fixtures/diag
rm -rf "$out"

put() { mkdir -p "$(dirname "$1")"; cat >"$1"; }

psi() { # file some10 some_total [full10 full_total]
  { echo "some avg10=$2 avg60=1.00 avg300=0.50 total=$3"
    echo "full avg10=${4:-0.00} avg60=0.00 avg300=0.00 total=${5:-0}"; } >"$1"
}

base() { # dir: a quiet two-core machine with one disk and no GPU
  local d=$1
  mkdir -p "$d/proc/pressure" "$d/cgroup"
  psi "$d/proc/pressure/cpu" 0.50 1000
  psi "$d/proc/pressure/memory" 0.00 0
  psi "$d/proc/pressure/io" 0.25 500
  put "$d/proc/vmstat" <<'EOF'
nr_free_pages 123456
pgpgin 1000
pswpin 10
pswpout 20
allocstall_dma 0
allocstall_dma32 1
allocstall_normal 2
allocstall_movable 3
pgscan_direct 40
pgmajfault 50
pgfault 99999
EOF
  put "$d/proc/interrupts" <<'EOF'
           CPU0       CPU1
  0:         10          0   IO-APIC    2-edge      timer
 27:       1200       3400  PCI-MSI-X  524288-edge      storage-q1
 28:        900        100  PCI-MSI-X  1048576-edge      net-q0
NMI:          1          2   Non-maskable interrupts
LOC:     500000     600000   Local timer interrupts
EOF
  put "$d/proc/softirqs" <<'EOF'
                    CPU0       CPU1
          HI:          0          0
       TIMER:      70000      80000
      NET_TX:          1          0
      NET_RX:       5000       6000
       BLOCK:         50         60
EOF
  put "$d/proc/modules" <<'EOF'
mod-a 90112 2 mod-b, Live 0x0000000000000000
mod-b 16384 1 - Live 0x0000000000000000
mod-c 4096 0 - Live 0x0000000000000000
EOF
  # Decoys: real files a reader must NOT touch (the ct006 allow-list test cuts them away).
  put "$d/proc/meminfo" <<<"MemTotal: 1 kB"
  put "$d/proc/stat" <<<"cpu 1 2 3 4"
  put "$d/sys/class/net/eth0/address" <<<"00:00:00:00:00:00"
  local sys=$d/sys c
  for c in 0 1; do
    put "$sys/devices/system/cpu/cpu$c/cpufreq/scaling_cur_freq" <<<"2400000"
    put "$sys/devices/system/cpu/cpu$c/cpufreq/scaling_max_freq" <<<"4000000"
    put "$sys/devices/system/cpu/cpu$c/cpufreq/cpuinfo_max_freq" <<<"4000000"
    put "$sys/devices/system/cpu/cpu$c/cpufreq/scaling_governor" <<<"powersave"
    put "$sys/devices/system/cpu/cpu$c/cpufreq/energy_performance_preference" <<<"balance_performance"
    put "$sys/devices/system/cpu/cpu$c/thermal_throttle/core_throttle_count" <<<"0"
    put "$sys/devices/system/cpu/cpu$c/thermal_throttle/package_throttle_count" <<<"0"
    put "$sys/devices/system/cpu/cpu$c/thermal_throttle/core_throttle_total_time_ms" <<<"0"
    put "$sys/devices/system/cpu/cpu$c/thermal_throttle/package_throttle_total_time_ms" <<<"0"
  done
  put "$sys/devices/system/cpu/intel_pstate/no_turbo" <<<"0"
  # read_ios merges sectors read_ticks write_ios merges sectors write_ticks in_flight io_ticks queue_time
  put "$sys/block/blk0/stat" <<<"   1000     0   80000    2000    500     0   40000    1500        0    3000    3500"
  put "$sys/block/blk0/queue/nr_requests" <<<"64"
  put "$sys/block/nvme0n1/stat" <<<"   9000     0  900000    1000   4000     0  400000     800        1    1500    1800"
  put "$sys/block/nvme0n1/queue/nr_requests" <<<"1023"
  put "$sys/block/loop0/stat" <<<"    10     0     80       1      0     0       0       0        0       1       1"
  put "$sys/block/loop0/queue/nr_requests" <<<"128"
  put "$sys/module/mod-a/version" <<<"1.2.3"
  # cgroup tree: system pressure is in /proc, the units below are the descent
  local u
  for u in user.slice user.slice/app-sample.scope user.slice/other.scope system.slice system.slice/svc-a.service; do
    mkdir -p "$d/cgroup/$u"
    psi "$d/cgroup/$u/cpu.pressure" 0.00 0
    psi "$d/cgroup/$u/memory.pressure" 0.00 0
    psi "$d/cgroup/$u/io.pressure" 0.00 0
    : >"$d/cgroup/$u/cgroup.procs"
    echo 0 >"$d/cgroup/$u/memory.swap.current"
  done
}

proc_entry() { # dir pid comm utime stime rss_pages read_bytes write_bytes
  local p=$1/proc/$2
  mkdir -p "$p"
  echo "arg" >"$p/cmdline"; echo "K=V" >"$p/environ"
  echo "$2 ($3) S 1 $2 $2 0 -1 4194560 100 0 0 0 $4 $5 0 0 20 0 1 0 5000 100000000 $6 18446744073709551615" >"$p/stat"
  echo "100000 $6 100 1 0 50 0" >"$p/statm"
  printf 'rchar: 1\nwchar: 1\nsyscr: 1\nsyscw: 1\nread_bytes: %s\nwrite_bytes: %s\ncancelled_write_bytes: 0\n' "$7" "$8" >"$p/io"
}

# calm: nothing to report
base "$out/calm"

# busy-cpu: system cpu pressure 55, descent ends at user.slice/app-sample.scope
d=$out/busy-cpu; base "$d"
psi "$d/proc/pressure/cpu" 55.00 90000000
psi "$d/cgroup/user.slice/cpu.pressure" 54.00 80000000
psi "$d/cgroup/user.slice/app-sample.scope/cpu.pressure" 50.00 70000000
psi "$d/cgroup/user.slice/other.scope/cpu.pressure" 2.00 1000
psi "$d/cgroup/system.slice/cpu.pressure" 4.00 2000
printf "4001\n4002\n" >"$d/cgroup/user.slice/app-sample.scope/cgroup.procs"
proc_entry "$d" 4001 worker-a 900 100 500 4096 8192
proc_entry "$d" 4002 worker-b 10 5 80 0 0

# busy-mem: memory pressure with full, a swapping unit
d=$out/busy-mem; base "$d"
psi "$d/proc/pressure/memory" 35.00 90000000 8.00 40000000
psi "$d/cgroup/system.slice/memory.pressure" 34.00 80000000 7.00 30000000
psi "$d/cgroup/system.slice/svc-a.service/memory.pressure" 33.00 70000000 7.00 30000000
echo 52428800 >"$d/cgroup/system.slice/svc-a.service/memory.swap.current"
printf "4101\n" >"$d/cgroup/system.slice/svc-a.service/cgroup.procs"
proc_entry "$d" 4101 svc-a-main 5 5 300000 0 0

# amd-gpu: amdgpu with a busy counter
d=$out/amd-gpu; base "$d"
put "$d/sys/class/drm/card0/device/uevent" <<<"DRIVER=amdgpu"
put "$d/sys/class/drm/card0/device/gpu_busy_percent" <<<"97"

# intel-gpu: i915 with only a clock
d=$out/intel-gpu; base "$d"
put "$d/sys/class/drm/card0/device/uevent" <<<"DRIVER=i915"
put "$d/sys/class/drm/card0/gt/gt0/rps_cur_freq_mhz" <<<"1200"
put "$d/sys/class/drm/card0/gt/gt0/rps_max_freq_mhz" <<<"1250"

# held-back: scaling max below the hardware maximum, turbo off
d=$out/held-back; base "$d"
put "$d/sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq" <<<"1800000"
put "$d/sys/devices/system/cpu/cpu1/cpufreq/scaling_max_freq" <<<"1800000"
put "$d/sys/devices/system/cpu/intel_pstate/no_turbo" <<<"1"

# throttled: counters that have moved
d=$out/throttled; base "$d"
put "$d/sys/devices/system/cpu/cpu0/thermal_throttle/core_throttle_count" <<<"7"
put "$d/sys/devices/system/cpu/cpu0/thermal_throttle/core_throttle_total_time_ms" <<<"1500"

# bare: a host that exposes none of it (containers, old kernels): empty roots
mkdir -p "$out/bare/proc" "$out/bare/sys" "$out/bare/cgroup"

# malformed: every source present but unparsable
d=$out/malformed; mkdir -p "$d/proc/pressure" "$d/sys/block/blk0/queue" "$d/cgroup"
echo "garbage" >"$d/proc/pressure/cpu"
echo "some avg10=abc" >"$d/proc/pressure/memory"
: >"$d/proc/pressure/io"
echo "pswpin notanumber" >"$d/proc/vmstat"
echo "not an interrupts file" >"$d/proc/interrupts"
echo "x" >"$d/sys/block/blk0/stat"

find "$out" -type d -empty | while read -r e; do : >"$e/.keep"; done
scripts/diag-fixtures-scan.sh "$out"
echo "wrote $(find "$out" -type f | wc -l) fixture files under $out"
