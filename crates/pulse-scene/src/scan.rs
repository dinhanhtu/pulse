//! Whether a snapshot carries a new process scan (CT-001 1.4): between scans the sampler repeats
//! the last table, and the panel must not rebuild its rows for a repeat.

use std::sync::Arc;

use pulse_core::procs::ProcTable;

pub fn is_new(seen: Option<&Arc<ProcTable>>, now: Option<&Arc<ProcTable>>) -> bool {
    match (seen, now) {
        (_, None) => false,
        (None, Some(_)) => true,
        (Some(a), Some(b)) => !Arc::ptr_eq(a, b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pulse_core::procs::{UnitNode, UnitPath};

    fn table() -> Arc<ProcTable> {
        Arc::new(ProcTable {
            entries: Vec::new(),
            tree: UnitNode::new(UnitPath::default()),
            cgroup_v2: true,
        })
    }

    #[test]
    fn a_repeated_table_is_not_a_new_scan_and_a_different_one_is() {
        let (a, b) = (table(), table());
        assert!(is_new(None, Some(&a)), "first table after opening");
        assert!(
            !is_new(Some(&a), Some(&a.clone())),
            "same Arc between scans"
        );
        assert!(is_new(Some(&a), Some(&b)), "the next scan");
        assert!(!is_new(Some(&a), None), "closed panel has nothing new");
        assert!(!is_new(None, None));
    }
}
