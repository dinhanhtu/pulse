//! `/proc/pressure/{cpu,memory,io}` and the same files inside a cgroup.

use std::path::Path;

use super::text;
use crate::diag::avail::{Avail, Source};
use crate::diag::types::{PsiLine, PsiPair, SysPsi};

fn line(l: &str) -> Option<PsiLine> {
    let field = |k: &str| l.split_ascii_whitespace().find_map(|f| f.strip_prefix(k));
    Some(PsiLine {
        avg10: field("avg10=")?.parse().ok()?,
        total_us: field("total=")?.parse().ok()?,
    })
}

/// `some` is required; `full` is `None` where the kernel does not write it.
pub fn parse(text: &str) -> Option<PsiPair> {
    let of = |kind: &str| text.lines().find(|l| l.starts_with(kind)).map(line);
    Some(PsiPair {
        some: of("some ")??,
        full: of("full ").flatten(),
    })
}

pub fn read_pair(path: &Path) -> Option<PsiPair> {
    parse(&text(path)?)
}

pub fn read_sys(proc: &Path) -> Avail<SysPsi> {
    let dir = proc.join("pressure");
    let sys = (|| {
        Some(SysPsi {
            cpu: read_pair(&dir.join("cpu"))?,
            memory: read_pair(&dir.join("memory"))?,
            io: read_pair(&dir.join("io"))?,
        })
    })();
    Avail::of(Source::Psi, sys)
}
