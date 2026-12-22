# Idea: "Why slow?" - kernel and driver facts that explain a slow PC, plus an optional local AI explainer

Status: idea capture for feature 002. Source for the requirement ids REQ-034 and up.

## The idea in the user's words

"access kernel, driver hardware, integrate small AI model that runs on mobile so it can run on this PC"

## Problem

pulse shows how much CPU, memory, disk and network is used. It does not say why the machine feels slow right now.
The kernel already knows: pressure stall information (PSI) says which resource tasks wait on, and which cgroup waits.
Thermal throttle counters, the cpufreq governor, interrupt and softirq rates, reclaim and swap counters, block-device
queues and GPU frequency say whether hardware or a driver is the limit. Today the user has to read ten files by hand.

## Goal

Part 1, "Why slow?" card (no AI): a card in both front ends that answers "why is my PC slow right now?" with a short ranked
list of findings. Each finding has a severity, one plain sentence, the evidence numbers, and the unit, cgroup or process
responsible when known. The findings come from deterministic rules over read-only, unprivileged kernel and driver data.
When nothing is wrong, the card says so calmly and explicitly.

Part 2, `pulse explain` (optional, small local AI model): a separate subcommand that takes the findings and key numbers,
scrubs them, and asks a small local model (0.5 to 3 billion parameters, GGUF class) to write a plain-language summary
and next steps. The rules findings stay the ground truth; the model only explains them.

## Scope - Part 1

- Per-cgroup PSI (cpu.pressure, memory.pressure, io.pressure, cgroup v2) names the cgroup or unit that causes stalls.
- CPU: thermal_throttle counters, the cpufreq governor, boost state, scaling max against current frequency.
- Interrupts: rates from /proc/interrupts and /proc/softirqs.
- Memory: reclaim, swap and page-fault rates from /proc/vmstat.
- Disk: queue depth and latency from /sys/block/*/stat, queue settings from /sys/block/*/queue.
- GPU: busy and frequency under /sys/class/drm for i915, xe and amdgpu. NVIDIA is out unless readable without root.
- Drivers: /proc/modules and /sys/module/*/version as an informational list.
- Every source has an "unavailable" path: a missing or unreadable source never breaks the card.
- The rules engine is pure and tested on fixtures, like the existing samplers. Fixtures use generic names only.
- Findings are stable: hysteresis, no flicker.
- The data is sampled only while the card is open, like the process panel. The 1.0 % idle limit with all cards folded still holds.
- The cost with the card open is measured and recorded. If it cannot meet the limit, the plan proposes a documented exception.

## Scope - Part 2

- A separate subcommand, off by default, never resident, never started by the window or the terminal front end.
- The snapshot of findings is scrubbed first: no host name, user name, path, command line or pid reaches the prompt.
  Unit names appear only as generic classes, or are removed.
- It runs a local model through a runtime the user installs. The plan compares: shell out to llama.cpp or ollama,
  link llama.cpp as a crate, or another route (candle, ort), and recommends one.
- It is fully local: no network, no telemetry, no model download by pulse.
- The model file is set in a config file. It is never bundled and never committed.
- Timeouts and a memory cap apply. The child process is spawned and killed in a defined way.
- With no runtime or no model, pulse prints a clear message and exits with a defined code. It does not crash.
- The prompt is a fixed template. It tells the model that the rules findings are ground truth.
- The interactive run can show the exact prompt before it is sent (a show-prompt or dry-run flag).
- Tests run without a model, with a fake runtime script. An optional real-model smoke test is marked as such.

## Constraints

- No root and no privileged helper, ever. RAPL, dmesg, perf and eBPF are out of scope because they need root.
- No toolkit types in pulse-core or pulse-scene. Both front ends read the same scene model.
- Idle: all cards folded stays at or below 1.0 % of one core. The card samples only while open.
- Files stay at 200 lines or fewer. Tests come first. No new dependency without a written justification.
- The repository is public. Fixtures and docs hold no real host names, user names, UUIDs, pids, unit names or home paths.
- The contracts CT-001 to CT-005 are Frozen. Any change to them is proposed in the plan and waits for the user.

## Non-goals

- Root-only data. Remote monitoring. Any network call. Automatic model download. A resident AI daemon. Cloud models.
- Any claim that the model's text is accurate. The rules are the source of truth.
- Fixing the slowness (no kill, no tuning). The card explains; it does not act.

## Acceptance (as the user stated it)

- A rules fixture per finding type, and tests for the unavailable-file paths.
- Both front ends show the card, with a parity test.
- Scrubber tests proving that no forbidden field reaches the prompt, including a property-style test with hostile unit
  names and paths.
- Fake-runtime tests for explain: no runtime, no model, timeout, non-zero exit, empty output.
- Idle-budget measurement tasks.
- README and ADR entries.
