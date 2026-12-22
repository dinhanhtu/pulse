//! A process table with groups, fed to the window and the terminal alike.

use pulse_core::fold::CardId;
use pulse_core::procs::tree::{Totals, build};
use pulse_core::procs::{ProcTable, ProcessEntry, UnitPath};

use super::Rig;

fn entry(pid: u32, unit: &str, name: &str, cpu: f32) -> ProcessEntry {
    ProcessEntry {
        pid,
        start_ticks: u64::from(pid),
        name: name.into(),
        cmdline: name.into(),
        uid: 1000,
        state: 'S',
        cpu_pct: cpu,
        rss: u64::from(pid) << 20,
        nice: 0,
        unit: UnitPath::parse(unit),
    }
}

pub fn table() -> ProcTable {
    let entries = vec![
        entry(1, "/system.slice/sshd.service", "sshd", 1.0),
        entry(2, "/system.slice/nginx.service", "nginx", 20.0),
        entry(3, "/system.slice/nginx.service", "nginx-worker", 30.0),
        entry(4, "/user.slice/app.scope", "firefox", 5.0),
    ];
    let tree = build(&entries, &Totals::new());
    ProcTable {
        entries,
        tree,
        cgroup_v2: true,
    }
}

impl Rig {
    /// Both front ends hold the table, as the sampler would have delivered it.
    pub fn with_procs() -> Self {
        let mut r = Self::new();
        let t = table();
        r.view.sync_procs(Some(&t), true);
        r.ui.procs.sync(Some(&t), &mut r.ui.fold, true);
        r.table = Some(t);
        r
    }

    /// A scan has not changed, a fold has: both rebuild their rows, as the next frame would, and a
    /// closed panel is given no table (BL-008).
    pub(super) fn resync(&mut self) {
        let open = self.view.fold.is_expanded(CardId::Processes);
        let t = self.table.as_ref().filter(|_| open);
        self.view.sync_procs(t, false);
        self.ui.procs.sync(t, &mut self.ui.fold, false);
    }
}
