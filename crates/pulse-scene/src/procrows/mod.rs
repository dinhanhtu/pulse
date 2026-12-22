//! The process panel as a flat list of rows: grouped by unit or flat, sorted and filtered.
//! Both front ends draw exactly these rows, so folding and search behave the same (FR-007).

use std::cmp::Ordering;
use std::collections::HashMap;

use pulse_core::fold::{FoldState, ProcMode, SortKey};
use pulse_core::procs::filter::{compare, flat, matches};
use pulse_core::procs::users::UserNames;
use pulse_core::procs::{ProcTable, ProcessEntry, UnitNode, UnitPath};

mod cursor;
mod picks;
pub use cursor::{Folded, RowCursor};
pub use picks::{Picks, seed_units};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    Group,
    Process,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProcRow {
    pub kind: RowKind,
    pub depth: u16,
    /// Unit name for a group, process name otherwise.
    pub label: String,
    pub cpu: f32,
    pub mem: u64,
    /// Processes in the whole subtree for a group.
    pub count: u32,
    pub pid: Option<u32>,
    pub user: String,
    pub nice: i32,
    /// The unit of a group, or the unit a process lives in (the key for folding).
    pub unit: UnitPath,
    /// `Some` only for groups: whether its members are listed below it.
    pub open: Option<bool>,
}

pub fn proc_rows(table: &ProcTable, fold: &FoldState, users: &UserNames) -> Vec<ProcRow> {
    let mut out = Vec::new();
    if fold.proc_mode == ProcMode::Flat {
        out.extend(
            flat(&table.entries, fold, users)
                .into_iter()
                .map(|e| process(e, 0, users)),
        );
        return out;
    }
    let by_pid: HashMap<u32, &ProcessEntry> = table.entries.iter().map(|e| (e.pid, e)).collect();
    let ctx = Ctx {
        by_pid,
        fold,
        users,
    };
    // The root cgroup is not a group the user needs to fold: its content starts the list.
    members(&table.tree, 0, &ctx, &mut out);
    out
}

struct Ctx<'a> {
    by_pid: HashMap<u32, &'a ProcessEntry>,
    fold: &'a FoldState,
    users: &'a UserNames,
}

fn process(e: &ProcessEntry, depth: u16, users: &UserNames) -> ProcRow {
    ProcRow {
        kind: RowKind::Process,
        depth,
        label: e.name.clone(),
        cpu: e.cpu_pct,
        mem: e.rss,
        count: 1,
        pid: Some(e.pid),
        user: users.name(e.uid),
        nice: e.nice,
        unit: e.unit.clone(),
        open: None,
    }
}

/// Own processes, then child units, each sorted by the fold's key.
fn members(n: &UnitNode, depth: u16, ctx: &Ctx, out: &mut Vec<ProcRow>) {
    let f = ctx.fold;
    let mut own: Vec<&ProcessEntry> = n
        .pids
        .iter()
        .filter_map(|p| ctx.by_pid.get(p).copied())
        .filter(|e| matches(e, &f.filter, ctx.users))
        .collect();
    own.sort_by(|a, b| compare(a, b, f.sort, f.sort_desc, ctx.users));
    out.extend(own.into_iter().map(|e| process(e, depth, ctx.users)));
    let mut kids: Vec<&UnitNode> = n.children.iter().collect();
    kids.sort_by(|a, b| unit_order(a, b, f));
    for k in kids {
        group(k, depth, ctx, out);
    }
}

fn unit_order(a: &UnitNode, b: &UnitNode, f: &FoldState) -> Ordering {
    let ord = match f.sort {
        SortKey::Cpu => a.cpu_pct.total_cmp(&b.cpu_pct),
        SortKey::Mem => a.mem.cmp(&b.mem),
        // Units have no pid or user; name order is the only meaningful one left.
        SortKey::Name | SortKey::Pid | SortKey::User => a
            .path
            .name()
            .to_lowercase()
            .cmp(&b.path.name().to_lowercase()),
    };
    let numeric = matches!(f.sort, SortKey::Cpu | SortKey::Mem);
    let ord = if f.sort_desc && (numeric || f.sort == SortKey::Name) {
        ord.reverse()
    } else {
        ord
    };
    ord.then_with(|| a.path.cmp(&b.path))
}

fn group(n: &UnitNode, depth: u16, ctx: &Ctx, out: &mut Vec<ProcRow>) {
    let at = out.len();
    out.push(ProcRow {
        kind: RowKind::Group,
        depth,
        label: n.path.name().to_owned(),
        cpu: n.cpu_pct,
        mem: n.mem,
        count: n.nprocs,
        pid: None,
        user: String::new(),
        nice: 0,
        unit: n.path.clone(),
        open: None,
    });
    members(n, depth + 1, ctx, out);
    let has_match = out.len() > at + 1;
    if !ctx.fold.filter.is_empty() && !has_match {
        out.truncate(at);
        return;
    }
    let open = ctx.fold.unit_open(&n.path, has_match);
    if !open {
        out.truncate(at + 1);
    }
    out[at].open = Some(open);
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_cursor;
#[cfg(test)]
mod tests_picks;
