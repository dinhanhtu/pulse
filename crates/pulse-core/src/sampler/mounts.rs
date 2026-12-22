//! Mounted filesystems, one entry per filesystem rather than per mount (TC-005).

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::snapshot::FsSample;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vfs {
    pub total: u64,
    pub free: u64,
    pub avail: u64,
}

pub fn statvfs(path: &str) -> Option<Vfs> {
    let s = rustix::fs::statvfs(path).ok()?;
    let unit = s.f_frsize;
    Some(Vfs {
        total: s.f_blocks * unit,
        free: s.f_bfree * unit,
        avail: s.f_bavail * unit,
    })
}

/// Real block filesystems only. Network filesystems are left out on purpose: `statvfs` on a
/// hung NFS or SMB mount blocks the whole sampling cycle.
const LOCAL_FS: [&str; 15] = [
    "ext2", "ext3", "ext4", "btrfs", "xfs", "f2fs", "vfat", "exfat", "ntfs", "ntfs3", "fuseblk",
    "zfs", "jfs", "bcachefs", "reiserfs",
];

struct Mount {
    point: String,
    fstype: String,
    source: String,
}

/// mountinfo escapes space, tab, newline and backslash as three octal digits.
fn unescape(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let oct = (b[i] == b'\\')
            .then(|| b.get(i + 1..i + 4))
            .flatten()
            .and_then(|d| std::str::from_utf8(d).ok())
            .and_then(|d| u8::from_str_radix(d, 8).ok());
        match oct {
            Some(c) => {
                out.push(c);
                i += 4;
            }
            None => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse(text: &str) -> Vec<Mount> {
    text.lines()
        .filter_map(|l| {
            let (head, tail) = l.split_once(" - ")?;
            let point = head.split(' ').nth(4)?;
            let mut t = tail.split(' ');
            Some(Mount {
                point: unescape(point),
                fstype: t.next()?.to_owned(),
                source: unescape(t.next()?),
            })
        })
        .collect()
}

/// The btrfs fsid whose `devices/` directory lists this block device, so a multi-device
/// filesystem mounted from one member is still recognised as one filesystem.
fn btrfs_uuid(sys_root: &Path, source: &str) -> Option<String> {
    let dev = source.rsplit('/').next()?;
    fs::read_dir(sys_root.join("fs/btrfs"))
        .ok()?
        .flatten()
        .find_map(|e| {
            e.path()
                .join("devices")
                .join(dev)
                .exists()
                .then(|| e.file_name().to_string_lossy().into_owned())
        })
}

pub fn filesystems(
    proc_root: &Path,
    sys_root: &Path,
    vfs: fn(&str) -> Option<Vfs>,
) -> Vec<FsSample> {
    let Ok(text) = fs::read_to_string(proc_root.join("self/mountinfo")) else {
        return Vec::new();
    };
    // key -> shortest mount point; `/` wins over `/nix/store`, `/home` over `/home/x/bind`.
    let mut best: HashMap<String, String> = HashMap::new();
    for m in parse(&text)
        .into_iter()
        .filter(|m| LOCAL_FS.contains(&m.fstype.as_str()))
    {
        let key = (m.fstype == "btrfs")
            .then(|| btrfs_uuid(sys_root, &m.source))
            .flatten()
            .unwrap_or_else(|| m.source.clone());
        if best.get(&key).is_none_or(|p| m.point.len() < p.len()) {
            best.insert(key, m.point);
        }
    }
    let mut out: Vec<FsSample> = best
        .into_iter()
        .filter_map(|(uuid, mount)| {
            let v = vfs(&mount)?;
            Some(FsSample {
                mount,
                fs_uuid: uuid,
                total: v.total,
                used: v.total.saturating_sub(v.free),
                avail: v.avail,
            })
        })
        .collect();
    out.sort_by(|a, b| a.mount.cmp(&b.mount));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(_: &str) -> Option<Vfs> {
        Some(Vfs {
            total: 1000,
            free: 400,
            avail: 350,
        })
    }

    #[test]
    fn multi_device_btrfs_is_listed_once_by_filesystem_uuid() {
        // TC-005: the real fixture has `/` and `/nix/store` on one two-device btrfs plus /boot.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let fs = filesystems(&root.join("proc"), &root.join("sys"), fake);
        let btrfs: Vec<_> = fs.iter().filter(|f| f.fs_uuid.contains('-')).collect();
        assert_eq!(btrfs.len(), 1, "{fs:?}");
        assert_eq!(
            (
                btrfs[0].mount.as_str(),
                btrfs[0].total,
                btrfs[0].used,
                btrfs[0].avail
            ),
            ("/", 1000, 600, 350)
        );
        assert_eq!(fs.len(), 2, "btrfs once and /boot (vfat): {fs:?}");
    }

    #[test]
    fn octal_escapes_and_pseudo_filesystems() {
        assert_eq!(unescape("/mnt/my\\040disk"), "/mnt/my disk");
        let m = parse(
            "1 0 8:1 / /mnt/a\\040b rw - ext4 /dev/sda1 rw\n2 0 0:5 / /proc rw - proc proc rw\n",
        );
        assert_eq!(m[0].point, "/mnt/a b");
        assert_eq!(m.len(), 2);
        assert!(!LOCAL_FS.contains(&m[1].fstype.as_str()));
    }
}
