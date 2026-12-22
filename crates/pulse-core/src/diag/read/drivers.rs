//! `/proc/modules` plus `/sys/module/<m>/version`: read once when the card opens (FR-014).

use std::path::Path;

use super::text;
use crate::diag::types::{Drivers, Module};

pub fn read(proc: &Path, sys: &Path) -> Drivers {
    let mut modules: Vec<Module> = text(&proc.join("modules"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let mut f = l.split_ascii_whitespace();
            let name = f.next()?;
            let used_by = f.nth(1)?.parse().ok()?;
            let version =
                text(&sys.join("module").join(name).join("version")).map(|v| v.trim().to_owned());
            Some(Module {
                name: name.to_owned(),
                version,
                used_by,
            })
        })
        .collect();
    modules.sort_by(|a, b| a.name.cmp(&b.name));
    Drivers { modules }
}
