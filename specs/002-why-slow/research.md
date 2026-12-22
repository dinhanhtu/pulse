---
artifact: research
feature: 002-why-slow
feat_code: WHY
status: draft
spec_version: 3
created: 2026-12-22
updated: 2026-12-22
pipeline_version: 1.0.10
model: anthropic/claude-sonnet-5-5
---
# Research: why slow — sources, rules, and the explain runtime

**Date**: 2026-12-22 | **Spec**: `spec.md` | **Method**: kernel documentation (docs.kernel.org, PSI), llama.cpp argument source and README through context7, host inspection of this laptop (read-only), reading the existing crates. Anything not measured is marked `[INFERENCE]`; every cost is `[INFERENCE]` until the spike task measures it.

## 1. Decision summary

| Question | Decision | Section |
|---|---|---|
| Where do findings come from | Deterministic rules over kernel counters; typed findings in `pulse-core::diag`, sentences in `pulse-scene::why` | 2, 3 |
| How is the culprit found | Bounded descent of cgroup v2 `*.pressure` files, then at most 32 pids | 2 |
| Cost control | Sample only while open; every `ceil(2 s / interval)` cycles; slow sources on the existing slow thread | 5 |
| Explain integration | **(a) shell out to a user-installed runtime; `llama-cli` preset recommended**, `ollama` and a custom argv as weaker or generic adapters | 4 |
| Explain privacy | Prompt built from a closed typed schema; no host string can enter | 6 |
| Memory cap | Polled resident-size watchdog (std only); hard cap through `systemd-run` is optional | 7 |
| New dependencies | None | 8 |

## 2. Sources on this host and what they give

Read-only recon of this laptop (Intel, cgroup v2). Names of units and devices are not recorded here (public repo).

| Source | Readable unprivileged here | Gives | Notes |
|---|---|---|---|
| `/proc/pressure/{cpu,memory,io}` | yes | `some`/`full` avg10/60/300 and total (µs) | `cpu full` is undefined at system level and is not read there (kernel PSI doc) |
| cgroup v2 `cpu.pressure`, `memory.pressure`, `io.pressure` | yes for the user's and system slices | same format per cgroup | the cgroup2 files use the same format as the system ones (kernel PSI doc); descent follows the highest child |
| `/proc/vmstat` | yes | `pswpin`, `pswpout`, `pgmajfault`, `allocstall_*`, `pgscan_direct` | cumulative counters; rates need two reads |
| `/proc/interrupts`, `/proc/softirqs` | yes | per-CPU counts per source; device label in the last column | on many-core hosts the file is wide; parse cost [INFERENCE: grows with cores x sources, measure] |
| `/sys/devices/system/cpu/cpu*/thermal_throttle/{core,package}_throttle_{count,max_time_ms,total_time_ms}` | yes (Intel only) | throttle counts and times | absent on AMD and VMs: unavailable path |
| `cpufreq/{scaling_governor,scaling_max_freq,cpuinfo_max_freq,scaling_cur_freq}`, `intel_pstate/no_turbo`, `cpufreq/boost` | yes | why the CPU is held back | `scaling_cur_freq` may involve a hardware round trip; the existing sampler already reads it on request [INFERENCE: cost per read to measure] |
| `/sys/block/*/stat`, `/sys/block/*/queue/{nr_requests,rotational}` | yes | IO counts, ticks, in-flight | await from `io_ticks`-based deltas; the existing disk sampler already parses `stat` |
| `/sys/class/drm/card*/device/gpu_busy_percent` | amdgpu only | GPU busy | not present for this iGPU |
| `/sys/class/drm/card*/gt/gt*/rps_cur_freq_mhz`, `rps_max_freq_mhz` (i915; xe has `freq0`) | frequency only | clock, not load | this laptop has no iGPU busy counter: the GPU rule here is a clock rule, worded as such |
| `/proc/modules`, `/sys/module/*/version` | yes | drivers, use count, version where it exists | informational, read once |

Not read (out of scope, need root or a privileged helper): RAPL energy counters, `dmesg`, `perf`, eBPF, `/proc/<pid>/io` of other users, NVIDIA through NVML.

## 3. Rule shape

Each rule is a pure function from two `DiagSample`s (previous and current) plus the window to an `Option<Candidate>`; candidates feed a hysteresis state machine per rule key (`FindingKind`, and device where it applies). The table of thresholds is one `const` table with the spec FR id beside each value. Values were chosen from the PSI scale in the kernel documentation (avg10 is a percentage of time stalled) and common practice; they are **defaults to tune, not validated against real incidents** `[INFERENCE]`.

Why PSI is the headline source: it reports the share of time tasks were stalled for a resource, which is "slow" in the user's sense, while utilisation alone is not (a busy CPU with nothing waiting is not slow). The other sources explain a PSI finding (swap rate, throttle, queue depth) or, for throttle and clocks, can explain slowness where PSI is low.

## 4. Explain runtime options (REQ-052)

The user's goal: a small model of the kind that runs on a phone, running on this PC.

| | (a) Shell out to a runtime the user installs | (b) Link llama.cpp in-process (`llama-cpp-2` crate) | (c) candle or ort in-process |
|---|---|---|---|
| Added to pulse | a child process spec, about 300 lines | C++ toolchain: clang for bindgen and cmake; build time; a static library of about 14 MB `[INFERENCE: crate docs]` | a large dependency tree; model formats differ (safetensors, ONNX) from the GGUF files people share for phones |
| Failure isolation | a runtime crash or memory overrun kills the child, not pulse | in-process: a crash or a memory overrun takes pulse down | same as (b) |
| Memory cap, kill | resident size polled, `SIGKILL` of one pid, always reaped | cannot cap or kill a running inference without cooperation of the library | same |
| Offline | runtime flags (`--offline` for llama-cli); pulse has no socket code | no network code in the library, but also no check | same |
| GPU (iGPU Vulkan) | decided by how the runtime was built; `-ngl` passes layers | crate feature `vulkan`, but then pulse build needs the Vulkan SDK | not generally supported |
| Idle cost | zero: nothing resident | zero if linked but unused; binary grows | binary grows |
| User effort | install a runtime and a model once | none after build | none after build |
| Verdict | **Recommended** | Rejected: breaks "pulse is small and the build is Rust-only", and puts the model's memory in pulse's process | Rejected: format mismatch and more dependency risk |

**Recommended: (a)**, with three adapters behind one `RuntimeSpec`:

- `llama-cli` (llama.cpp): the primary. One-shot, no daemon, no socket, killable. Flags verified against the llama.cpp argument source: `-m` model, `-p` prompt, `-n` max new tokens, `-c` context, `-t` threads, `-ngl` GPU layers, `-no-cnv` (no interactive conversation), `-st`/`--single-turn`, `--no-display-prompt`, `--log-disable`, `--offline` (forces the cache, prevents network access). Flag sets differ between llama.cpp versions, so the preset is verified against the installed build by the optional smoke test, and the `custom` kind lets a user adjust it without a pulse release.
- `ollama`: supported but weaker, and stated so: it needs the user's resident daemon, its client talks to that daemon over a loopback socket, the model lives in the daemon (pulse cannot cap its memory), and the model is a name, not a file. The adapter runs `ollama run <name> --keepalive 0`.
- `custom`: argv template with placeholders; no shell; the runtime must not fork or the guarantees (kill, cap) do not hold.

This host has `ollama` and a 3 B model installed and no `llama-cli`, so the optional smoke test would use the ollama adapter unless the user installs llama.cpp (question to the user).

**CPU against Vulkan iGPU**: default `gpu_layers = 0` (CPU). The user opts into offload only if their runtime was built with Vulkan. Whether it is faster on this iGPU is not measured by this feature; the iGPU shares system memory, so a large gain is not assumed `[INFERENCE]`. The optional smoke task records both if the user wants.

## 5. Cost model for the card

- Folded: no read. A counter test asserts it (pattern of `process_scans()` in the existing sampler tests).
- Open: one diagnostic cycle every `ceil(2 s / interval)` cycles (2 s at the default 1 s interval). Files per cycle: about 3 pressure + 1 vmstat + 1 interrupts + 1 softirqs + per-core throttle/cpufreq (reuse the existing per-core frequency read) + per-device `stat` (reuse the disk sampler read) + the descent (at most 40) + drm. A rough count is 60 to 100 small reads `[INFERENCE]`.
- Target at most 4 ms CPU per cycle, about 0.2 % at a 2 s period `[INFERENCE: 4 ms / 2 s]`; the card alone should then stay near the folded 0.40 to 0.53 % plus that. The existing open-Processes cost (2.16 to 2.18 % A, 1.60 to 1.63 % B, ADR-007) is dominated by the process scan, not by this card.
- Unknown and decided by the spike: cost of `scaling_cur_freq`, `/proc/interrupts` on this CPU count, and the drm files. Decision rule: a source over 1 ms per read moves to the slow thread (4 s), and its rate is shown with that lag.
- If the card alone exceeds 1.0 %, the plan's draft exception (ADR-011, only if needed) goes to the user; it is not written into `docs/decisions` this turn.

## 6. Scrubbing by construction

A filter that removes bad strings is a blacklist and fails on the name nobody thought of. Instead `ExplainInput` is a closed struct of enums and numbers (data-model.md), and the prompt template can only read it. The class of a unit is decided from the shape of its cgroup path (`user.slice/.../app-*.scope` → application, `system.slice/*.service` → system service, `*/session-*.scope` → user session, container runtimes' slices → container, else unknown), and the name itself is dropped at that point. A property test generates hostile strings (newlines, control characters, `/home/...`, instruction text, very long names, non-UTF-8 lossy forms) for units, devices and interrupt labels and asserts the prompt equals the benign twin and that every byte is in the template vocabulary or a digit, point or space.

What stays in the prompt: finding kind and severity, rounded numbers (percent, per-second rates, milliseconds), the class enums, the logical CPU count and memory size in GiB (rounded), and which data was not available.

What does not: unit, cgroup, process and device names, paths, command lines, pids, user and host names, timestamps, uptime, raw counters, the driver list.

The model's output is treated as untrusted text: control and escape characters are stripped, length capped, and it is never executed or parsed.

## 7. Spawn, limits and kill (std only)

- `std::process::Command` with an argv vector; no shell. Prompt as the `{prompt}` argument, or on standard input for custom templates that ask for it.
- The child stays in pulse's process group so the terminal's Ctrl-C reaches it. `process_group(0)` would orphan it on Ctrl-C, and `pre_exec` or a parent-death signal needs `unsafe`, which the workspace forbids. Limitation, documented: a `SIGTERM` sent to pulse alone, or a runtime that forks, can leave an orphan.
- A loop polls `try_wait` every 50 ms, and every 200 ms checks the deadline and `VmRSS` from `/proc/<pid>/status`. Breach: `Child::kill()` then `wait()`. The cap is soft: a runtime can allocate between two polls `[INFERENCE: llama.cpp maps the model file, so resident size grows during load; the cap should be sized for the model]`. After spawn the child's priority is raised to nice 10 with `rustix::process::setpriority`.
- stdout is read by a thread with a 64 KiB cap; stderr with an 8 KiB cap, shown only on failure.
- Optional hard cap (P3): `systemd-run --user --scope -p MemoryMax=<cap> -p MemorySwapMax=0 -- <runtime ...>`; needs a user manager with the memory controller delegated; fallback to the watchdog with one stderr line. Not verified on a systemd-less host. This host's user manager has the memory controller.

## 8. Dependencies

No new external crate. `pulse-explain` uses `serde` and `toml` (already in the workspace), `rustix` (already, feature `process` for `setpriority`), and `pulse-core`. clap is already in the `pulse` binary. Alternatives considered and rejected: `llama-cpp-2` (section 4), `reqwest`/`ureq` to talk to an ollama HTTP server (violates "no network code" for what a child process can do), `wait-timeout` (a 10-line loop replaces it).

## 9. What could invalidate this research

- A source that costs several ms per read on the user's laptop (spike).
- A llama-cli build on the user's machine with different flag names (smoke test and `custom`).
- Kernels with PSI compiled out (`psi=0`): the card then relies on vmstat, devices and hardware sources only, and says what is missing.
