//! Flat process list: sort and search (TC-019, FR-007, FR-019).

use std::cmp::Ordering;

use super::ProcessEntry;
use super::users::UserNames;
use crate::fold::{FoldState, SortKey};

/// Case-insensitive substring over name, command line, unit, user name and pid.
pub fn matches(e: &ProcessEntry, needle: &str, users: &UserNames) -> bool {
    if needle.is_empty() {
        return true;
    }
    let n = needle.to_lowercase();
    let has = |s: &str| s.to_lowercase().contains(&n);
    has(&e.name)
        || has(&e.cmdline)
        || has(&e.unit.to_string())
        || has(&users.name(e.uid))
        || e.pid.to_string().contains(&n)
}

pub fn compare(
    a: &ProcessEntry,
    b: &ProcessEntry,
    key: SortKey,
    desc: bool,
    users: &UserNames,
) -> Ordering {
    let ord = match key {
        SortKey::Cpu => a.cpu_pct.total_cmp(&b.cpu_pct),
        SortKey::Mem => a.rss.cmp(&b.rss),
        SortKey::Pid => a.pid.cmp(&b.pid),
        SortKey::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        SortKey::User => users.name(a.uid).cmp(&users.name(b.uid)),
    };
    // Descending reverses the key only; the pid tie-break keeps equal rows from jumping.
    (if desc { ord.reverse() } else { ord }).then(a.pid.cmp(&b.pid))
}

/// The rows of the flat view in `fold`'s sort order, limited to `fold.filter`.
pub fn flat<'a>(
    entries: &'a [ProcessEntry],
    fold: &FoldState,
    users: &UserNames,
) -> Vec<&'a ProcessEntry> {
    let mut rows: Vec<&ProcessEntry> = entries
        .iter()
        .filter(|e| matches(e, &fold.filter, users))
        .collect();
    rows.sort_by(|a, b| compare(a, b, fold.sort, fold.sort_desc, users));
    rows
}

#[cfg(test)]
mod tests {
    use super::super::tree::entry;
    use super::*;

    fn users() -> UserNames {
        UserNames::parse("root:x:0:0::/:/bin/sh\nalice:x:1000:100::/:/bin/sh\n")
    }

    #[test]
    fn sorts_by_memory_descending_with_pid_tie_break() {
        let e = [
            entry(3, "/a", 1.0, 50),
            entry(1, "/a", 9.0, 50),
            entry(2, "/b", 5.0, 70),
        ];
        let mut f = FoldState::default();
        f.set_sort(SortKey::Mem);
        let pids: Vec<u32> = flat(&e, &f, &users()).iter().map(|p| p.pid).collect();
        assert_eq!(pids, [2, 1, 3]);
        f.set_sort(SortKey::Mem);
        assert_eq!(
            flat(&e, &f, &users())
                .iter()
                .map(|p| p.pid)
                .collect::<Vec<_>>(),
            [1, 3, 2]
        );
    }

    #[test]
    fn search_matches_name_cmdline_unit_user_and_pid() {
        let mut e = entry(4242, "/system.slice/docker.service", 1.0, 1);
        e.name = "Worker".into();
        e.cmdline = "/usr/bin/worker --serve".into();
        let u = users();
        for q in ["work", "SERVE", "docker", "alice", "424"] {
            assert!(matches(&e, q, &u), "{q}");
        }
        assert!(!matches(&e, "nginx", &u));
        assert!(matches(&e, "", &u));
    }
}
