# Cost spike (INFRA-003)

`scripts/diag-cost.sh` runs `crates/pulse-core/examples/diag_cost.rs` from a release build on the
development laptop. It is not quiet: load1 6.3 for both runs, cpu pressure some avg10 4.3 and 4.6.
Each source is read 200 times after one dropped warm-up read. Wall microseconds; the task asked for
"time and CPU" per source, and only wall time is measured (every read is a short synchronous
syscall sequence, so wall is an upper bound on CPU).

| source | run 1 p50 / p95 / max | run 2 p50 / p95 / max |
|---|---|---|
| psi (3 files) | 22 / 27 / 35 | 40 / 47 / 107 |
| vmstat | 41 / 69 / 102 | 142 / 188 / 204 |
| interrupts + softirqs | 57 / 62 / 92 | 111 / 158 / 194 |
| thermal_throttle | 156 / 177 / 249 | 286 / 316 / 788 |
| cpufreq | 66 / 101 / 224 | 112 / 122 / 201 |
| blocks | 9 / 10 / 61 | 16 / 17 / 27 |
| gpu (i915 clocks) | 14 / 22 / 137 | 23 / 26 / 84 |
| cgroup descent, every pressure forced over its threshold (33 pressure files) | 152 / 211 / 480 | 228 / 244 / 255 |
| **whole `read_sample`, quiet host (no descent)** | **410 / 1056 / 1327** | **591 / 814 / 841** |
| drivers, once when the card opens | 412 / 672 / 1100 | 650 / 725 / 818 |

Run 2 is slower across the board than run 1 (the CPU was at a lower clock or busier); the spread
between the runs is larger than the spread inside one, so the numbers below are read as a range.

Decision rule from the plan: a source over 1 ms goes to the slow thread; a total over 4 ms per cycle
lengthens the cadence; otherwise stop and ask about ADR-011.

- No single source reaches 1 ms at p95 (worst p95 is 316 us for `thermal_throttle`, the slowest
  steady source: one read per core plus one per package). The worst single read was 788 us.
- A whole cycle without the descent is 0.4-0.6 ms at p50 and 0.8-1.1 ms at p95, 1.3 ms at worst.
  Adding the forced descent (p95 0.24 ms, max 0.48 ms) gives at most about 1.8 ms: under 4 ms.
- The drivers read is a one-off that peaked at 1.1 ms, once per card opening. It runs on the
  sampler thread: one read over 1 ms that never repeats does not justify a thread hand-off.

Outcome: every source is read synchronously on the sampler thread, on the diag cadence of
`ceil(2 s / interval)` cycles; the slow-thread hand-off and the cadence back-off are NOT built,
because the rule's thresholds are not met (deviation from the BE-019 wording "sources measured over
1 ms go to the slow thread": there are none). At the default 1 s interval one cycle per 2 s costs
about 0.3 ms/s, i.e. 0.03% of one core [INFERENCE from the p50 above]; the real answer is the
card-open idle measurement in `measurements.md`. Reads are page-cache-warm after the first.
