# Data Model: pulse

**Spec**: `spec.md` | **Storage**: in-memory only, plus one optional TOML state file. No database, no migrations. (data_modeling.safe_migrations: the state file carries a `version`; an unknown or corrupt file is ignored and left untouched, so there is nothing to migrate.)

Types are Rust sketches in `pulse-core` (toolkit-free). Ownership: core owns all of them; front ends only read snapshots and mutate `FoldState` through its methods.

## Snapshot (immutable, one per sample)

```text
Snapshot { seq: u64, at: Instant, wall: SystemTime, dt: Duration,   // dt = elapsed between cycle starts (gap detection only; not a rate divisor)
           cpu: CpuSample, mem: MemSample, disks: Vec<DiskSample>, fs: Vec<FsSample>,
           nets: Vec<NetSample>, temps: Vec<TempSample>, battery: Option<BatterySample>,
           gpu: Option<GpuSample>, procs: Option<Arc<ProcTable>> /* only while the panel is visible; the last scan's table, repeated (same Arc) on cycles that do not scan: CT-001 1.4 */ }
CpuSample  { total_pct: f32, per_core: Vec<CoreSample{pct, freq_khz: Option<u32>}>, fresh: bool }   // pct 0..100 of that core; total 0..100 of all cores
MemSample  { total, used, cached, buffers, available, swap_total, swap_used }           // bytes
DiskSample { dev: String, read_bps: f64, write_bps: f64, busy_pct: Option<f32>, fresh: bool }
FsSample   { mount: String, fs_uuid: String, total, used, avail }                        // one entry per fs_uuid
NetSample  { iface: String, rx_bps: f64, tx_bps: f64, up: bool, fresh: bool }
TempSample { label: String, celsius: f32 }                                               // hwmon
BatterySample { pct: f32, charging: bool, watts: Option<f32>, eta_min: Option<u32> }
GpuSample  { util_pct: f32 }   // only when an unprivileged utilisation counter is readable
```

Constraints: all rates are `Δcounter / Δt` where `Δt` is the time between the two reads of that same counter, stamped at the read (CT-001 1.2); a negative delta yields `None`/skip for that field in that sample (EC2). `FsSample` is unique per `fs_uuid` (btrfs multi-device appears once). When no filesystem UUID is available it falls back to the source device path.
`fresh = false` means no valid delta this cycle (counter reset or first read): the field keeps the last good value and `History` records a gap. `fs`, `temps`, `battery` and `gpu` come from the 4 s slow thread (CT-001 1.1) and can be up to 4 s old.

## Series and History

```text
Series<T> { cap: usize /*default 300*/, buf: ring of (seq, at, Option<T>) }   // None = gap (EC6)
History   { cpu_total, cpu_core[n], mem_used, swap_used, net_rx[iface], net_tx[iface],
            disk_r[dev], disk_w[dev], temp[label], battery_pct }                // created lazily per visible series
```

Invariants: `len <= cap` always; pushing at capacity overwrites the oldest; series for devices that disappear are dropped after one full window; memory use is `O(cap x series)`.

## Process model

```text
ProcessEntry { pid: u32, start_ticks: u64, name: String, cmdline: String, uid: u32, state: char,
               cpu_pct: f32 /*of one core*/, rss: u64, nice: i32, unit: UnitPath }
UnitPath(Vec<String>)                       // e.g. ["", "system.slice", "sshd.service"]
UnitNode { path: UnitPath, children: Vec<UnitNode>, pids: Vec<u32>, cpu_pct: f32, mem: u64, nprocs: u32, totals_from: Cgroup|ProcSum }
ProcTable { entries: Vec<ProcessEntry>, tree: UnitNode, cgroup_v2: bool }
StaticCache: HashMap<(pid, start_ticks), {name, cmdline, uid, unit}>              // EC5; evicted when the pid disappears
```

Invariants: `node.nprocs == pids.len() + sum(children.nprocs)`; when `totals_from == ProcSum`, `node.cpu_pct == sum(member cpu_pct)`; every pid appears in exactly one node. (BL-004 property test.)

## FoldState (plain data, shared by A and B)

```text
FoldState { expanded_cards: BTreeSet<CardId>, folded_units: BTreeSet<UnitPath>,
            proc_mode: Grouped|Flat, sort: SortKey{Cpu,Mem,Pid,Name,User}, sort_desc: bool,
            filter: String /*never persisted*/, theme: ThemeChoice{Dark,Light}, reduce_motion: bool,
            units_seeded: bool /*the panel folded the top-level units once; persisted, see ui.toml*/ }
ops: toggle_card(id), toggle_unit(path), set_sort(key), set_filter(s), toggle_theme()
CardId = Cpu | Memory | Disk | Network | Temperature | Battery | Gpu | Processes
```

Defaults: all cards folded, process panel folded, grouped mode, sort CPU desc, dark theme.

## Theme tokens

```text
Palette { bg, card, card_hover, text, text_dim, accent_cpu, accent_mem, accent_disk, accent_net,
          accent_temp, accent_batt, danger, focus }      // each an sRGB RGBA; two instances: dark, light
```

Contrast rule: `text` on `bg` and on `card` >= 4.5:1 in both instances (unit test).

## Actions

```text
ActionKind    = Signal(Term|Kill|Stop|Cont) | Renice(i32)
Target        { pid: u32, start_ticks: u64, name: String, uid: u32 }
Pending       { token: u64, kind: ActionKind, target: Target, created: Instant }   // exists only between request() and confirm()/cancel()
ActionOutcome = Done | Refused(Reason) | Failed(errno)
Reason        = NotOwner | IsInit | IsSelf | IdentityChanged | WouldRaisePriority /*lower nice*/ | ReadOnly | Gone | Busy | Expired
```

## State file `$XDG_STATE_HOME/pulse/ui.toml` (the only file pulse writes)

```toml
version = 1
theme = "dark"                 # dark | light
expanded = ["cpu", "network"]
folded_units = ["/system.slice/docker.service"]
proc_mode = "grouped"
sort = "cpu"                   # cpu | mem | pid | name | user
sort_desc = true
units_seeded = true            # the first-open folding of the top-level units has happened
```

`units_seeded` exists because an empty `folded_units` is ambiguous: a new file has it and so does a tree the user unfolded completely. Without the marker the second reading would be folded again on the next start. A file without the key reads as `false` (version stays 1: the key is additive). The marker never causes a write on its own; it is saved with the next change the user makes (FR-037).

Written atomically (write temp file in the same directory, then rename); `filter` is never persisted; `--no-state` disables read and write; an invalid file is ignored and not rewritten until the user changes a setting (DATA-003).

## Terminal capabilities (B)

```text
TerminalCaps { graphics: Kitty|Sixel|None, cell_px: (u16,u16), cols: u16, rows: u16,
               in_tmux: bool, passthrough: bool, source: Detected|Forced }
```
