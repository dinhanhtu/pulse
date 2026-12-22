---
artifact: data-model
feature: 002-why-slow
feat_code: WHY
status: draft
spec_version: 1
created: 2026-12-22
updated: 2026-12-22
pipeline_version: 1.0.10
model: anthropic/claude-sonnet-5-5
---
# Data Model: why slow

**Spec**: `spec.md` | **Storage**: in-memory only. One new read-only file: `explain.toml` (config of `pulse explain`, never written). No database, no migrations; `ui.toml` gains a value (`"why"` in `expanded_cards`) with no version change needed (see Compatibility).

Rust sketches. Ownership: `pulse-core::diag` owns the data and the engine; `pulse-scene::why` owns the card text; `pulse-explain` owns `ExplainInput` and the config. Front ends only read.

## Collected data (pulse-core::diag)

```text
Snapshot (CT-001 1.5, additive) { ..., diag: Option<Arc<Diagnosis>> }   // Some only while VisibleSet.why_slow; same Arc repeated on cycles that do not sample
VisibleSet (additive)           { ..., why_slow: bool }

DiagSample { at: Instant,                       // stamped right after the reads (CT-001 1.2 rule)
             psi: Avail<SysPsi>,               // cpu/memory/io: some{avg10,total_us}, full{...} (cpu full absent)
             vm: Avail<VmCounters>,            // pswpin, pswpout, pgmajfault, allocstall_sum, pgscan_direct
             irq: Avail<IrqCounters>,          // total + top sources: (label, count) pairs, softirq NET_RX, TIMER, ...
             throttle: Avail<Throttle>,        // sum core_throttle_count, package_throttle_count, total_time_ms
             freq: Avail<FreqFacts>,           // cur_khz, max_khz, cpuinfo_max_khz, governor, no_turbo, boost, epp
             blocks: Avail<Vec<BlockStat>>,    // dev, ios, ticks_ms, io_ticks_ms, in_flight, nr_requests, class
             gpu: Avail<GpuFacts>,             // driver, busy_pct: Option, cur_mhz, max_mhz
             culprit: Option<CulpritProbe> }   // result of the cgroup descent for the worst resource, see below
Avail<T>   = Ok(T) | Unavailable(Source)       // Source = Psi | CgroupPsi | Vmstat | Interrupts | Throttle | Cpufreq | Blocks | Gpu
CulpritProbe { resource: Cpu|Memory|Io, unit: UnitPath, unit_pct: f32, top_pid: Option<{comm: String, measure: f64}> }
Drivers { modules: Vec<{name, version: Option<String>, used_by: u32}> }   // read once per card open, not in DiagSample
```

Constraints: every counter in a sample is read once; a rate exists only between two samples of the same counter and only if the later value is not smaller (a smaller one skips the rate for that sample, EC4). `Avail::Unavailable` carries the source so the card can name it; it is never converted to zero.

## Engine output (pulse-core::diag)

```text
Diagnoser { rules: &'static [Rule], state: HashMap<FindingKey, RuleState>, prev: Option<DiagSample>, samples: u32 }
Diagnoser::push(&mut self, s: DiagSample) -> Diagnosis                          // pure: no I/O, no clock

Diagnosis { ready: bool,                          // false until 2 samples (rates need 2)
            findings: Vec<Finding>,               // ranked, at most 8
            calm: Option<CalmFacts>,              // Some iff ready && findings.is_empty() && no required source unavailable
            unavailable: Vec<Source>,             // sources that could not be read, for the dim line
            drivers: Option<Arc<Drivers>> }

Finding { kind: FindingKind, severity: Severity, evidence: Evidence, unit: Option<UnitPath>, process: Option<ProcName>, raised_at_sample: u32 }
FindingKind = CpuPressure | MemoryPressure | IoPressure | DiskLatency | ThermalThrottle | CpuHeldBack | InterruptLoad | GpuBusy
Severity    = Info | Warning | Critical          // ordered
Evidence    = typed numbers for that kind: Psi{some10, full10: Option}, Swap{in_pps, out_pps}, Reclaim{direct_pps},
              Faults{major_pps}, Disk{dev_class, await_ms, in_flight, nr_requests, iops}, Throttle{count_delta, ms_per_10s},
              HeldBack{cur_khz, max_khz, reason: Governor|ScalingMax|NoTurbo|BoostOff|Epp}, Irq{class, per_s, total_per_s},
              Gpu{busy_pct: Option, cur_mhz, max_mhz}
CalmFacts { cpu_some10, mem_some10, io_some10 }

RuleState { over_count: u8, under_count: u8, active: Option<Severity>, pending_up: u8, pending_down: u8,
            culprit: Option<UnitPath>, culprit_votes: u8, raised_at_sample: u32 }   // sample counts, never time
```

Invariants: `findings.len() <= 8`; ranking is `(severity desc, RuleKind::priority asc, raised_at_sample asc)` and never reads the evidence values; an active finding's `severity`, `unit` and `process` change only through `RuleState` transitions (hysteresis FR-020); `calm.is_some()` implies `ready && findings.is_empty() && unavailable.is_empty()` for the sources that the registered rules require (a missing GPU source alone does not block calm; a missing PSI does).

Thresholds (defaults, one table `rules/table.rs`, spec FR ids beside each): cpu PSI 20/50; memory PSI 10/30 or full 5; io PSI 10/30; swap 100 pages/s; major faults 200/s; disk await 50/200 ms with at least 5 IO/s, queue 0.8 x nr_requests; throttle any rise (critical 1000 ms per 10 s); busy CPU 70 %; interrupts 20 000/s one source, 50 000/s total, NET_RX or TIMER 20 000/s; GPU busy 95 %. All `[INFERENCE]` defaults.

## Scene model (pulse-scene::why)

```text
WhyModel { headline: String,                       // "Checking...", "Nothing is slowing this PC right now", "Nothing found", "Slow: memory"
           rows: Vec<WhyRow>,                      // findings, then the calm figures or nothing
           unavailable_line: Option<String>,       // "Not available here: pressure, GPU"
           drivers: Option<Vec<String>>,           // "name version (n)" lines, shown only when expanded
           help: Option<String> }                  // interval note (EC10) when interval > 2 s
WhyRow   { severity: Severity, word: &'static str, sentence: String, evidence: String, who: Option<String> }
```

`CardId::Why` (`fold.rs`) renders as a `CardModel` head (title "Why slow?", value = headline, subtitle fixed, accent = new severity token) plus the `WhyModel` body, built by `why_model(&Diagnosis, interval) -> WhyModel`. The sentence text exists only here (one wording for both front ends). A new palette token family (`Warn`, `Crit`, and `Info` re-using an existing neutral) is part of the CT-002 amendment.

Compatibility: `CardId` is serde `lowercase`; a `ui.toml` containing `"why"` read by an older binary is an unknown variant, so the file is treated as corrupt and ignored, untouched (existing DATA-003 behaviour). The state file is not migrated.

## Explain (pulse-explain)

```text
ExplainInput { machine: Machine{ cpus: u16, mem_gib: u16 },
               findings: Vec<InputFinding>, unavailable: Vec<SourceClass> }
InputFinding { kind: FindingKind, severity: Severity, nums: Vec<(NumKey, f32)>,   // NumKey is a closed enum; value rounded
               who: Option<WhoClass>, device: Option<DeviceClass>, irq: Option<IrqClass> }
WhoClass    = UserSession | SystemService | Application | Container | Unknown      // from cgroup path shape only
DeviceClass = Nvme | Sata | Mmc | Virtual | Other        IrqClass = Storage | Network | Wireless | Gpu | Timer | Other
SourceClass = Pressure | Memory | Interrupts | Thermal | Frequency | Disk | Gpu
```

No `String` field exists in `ExplainInput`: a host-derived string cannot be represented (this is the by-construction guarantee; the property test confirms it on the built prompt).

```text
ExplainConfig  (explain.toml, read-only, all keys optional except as noted)
  [runtime]  kind = "llama-cli" | "ollama" | "custom"     # required
             command = "llama-cli"                         # name on PATH or absolute path
             model = "/abs/path/model.gguf"                # llama-cli: file; ollama: model name; required
             threads = <logical cpus / 2>   context = 2048   max_tokens = 400   gpu_layers = 0
             args = ["-m", "{model}", ...]                 # custom only; placeholders {model} {threads} {ctx} {max_tokens} {prompt}
             hard_cap = "off" | "auto"                     # P3, default "off"
  [limits]   timeout_secs = 120 (5..600)   memory_mib = 4096 (>= 256)
RuntimeSpec    { program: PathBuf, argv: Vec<String>, stdin: Option<String> }    // built from config + prompt; no shell
ExplainOutcome = Text(String) | Failure(Reason)
Reason = NoRuntime | NoModel | RuntimeFailed | Timeout | EmptyOutput        // maps to exit codes 5, 6, 7, 8, 9
```

Validation: unknown keys are a usage error (exit 64); out-of-range numbers are a usage error naming the key; `model` must be absolute for llama-cli and custom.

## Fixtures

New fixture roots under `crates/pulse-core/tests/fixtures/diag/<case>/{proc,sys}` hold generic captured-shape files (not captures of this host: unit names `app-sample.scope`, `svc-a.service`, devices `blk0`). A `cgroup` fixture tree for the descent has one hot leaf and two quiet siblings. Rules are also tested from in-memory `DiagSample` series, so most tests need no files.
