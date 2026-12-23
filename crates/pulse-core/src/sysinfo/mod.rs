//! On-demand, read-only, unprivileged system, hardware, Wi-Fi, MAC, and VPN facts.
//! Never runs on the 1 Hz sampler loop and never opens any network socket.

use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskInfo {
    pub dev: String,
    pub model: Option<String>,
    pub kind: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WirelessInfo {
    pub iface: String,
    pub link_quality: Option<f32>,
    pub signal_dbm: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetLinkInfo {
    pub iface: String,
    pub mac: Option<String>,
    pub up: bool,
    pub vpn: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SystemInfo {
    pub cpu_model: Option<String>,
    pub manufacturer: Option<String>,
    pub product_name: Option<String>,
    pub kernel: Option<String>,
    pub os_name: Option<String>,
    pub disks: Vec<DiskInfo>,
    pub wireless: Vec<WirelessInfo>,
    pub links: Vec<NetLinkInfo>,
}

pub fn read_system() -> SystemInfo {
    read(Path::new("/proc"), Path::new("/sys"), Path::new("/etc"))
}

pub fn read(proc_root: &Path, sys_root: &Path, etc_root: &Path) -> SystemInfo {
    let dmi = sys_root.join("devices/virtual/dmi/id");
    SystemInfo {
        cpu_model: read_cpu_model(&proc_root.join("cpuinfo")),
        manufacturer: clean_dmi(&dmi.join("sys_vendor")),
        product_name: clean_dmi(&dmi.join("product_name")),
        kernel: trimmed(&proc_root.join("sys/kernel/osrelease")),
        os_name: read_os_name(&etc_root.join("os-release")),
        disks: read_disks(&sys_root.join("block")),
        wireless: read_wireless(&proc_root.join("net/wireless")),
        links: read_links(&sys_root.join("class/net")),
    }
}

fn trimmed(path: &Path) -> Option<String> {
    let s = fs::read_to_string(path).ok()?;
    let t = s.trim();
    (!t.is_empty()).then(|| t.to_owned())
}

fn clean_dmi(path: &Path) -> Option<String> {
    trimmed(path).filter(|s| {
        let lower = s.to_ascii_lowercase();
        !lower.contains("to be filled by o.e.m.")
            && lower != "default string"
            && lower != "not specified"
            && lower != "none"
    })
}

fn read_cpu_model(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    text.lines().find_map(|line| {
        let (k, v) = line.split_once(':')?;
        (k.trim() == "model name" && !v.trim().is_empty()).then(|| v.trim().to_owned())
    })
}

fn read_os_name(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    text.lines().find_map(|line| {
        let v = line.strip_prefix("PRETTY_NAME=")?;
        let unquoted = v.trim().trim_matches('"');
        (!unquoted.is_empty()).then(|| unquoted.to_owned())
    })
}

fn read_disks(block_dir: &Path) -> Vec<DiskInfo> {
    let mut entries: Vec<_> = fs::read_dir(block_dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    entries
        .into_iter()
        .filter_map(|p| {
            let dev = p.file_name()?.to_str()?.to_owned();
            if dev.starts_with("loop") || dev.starts_with("ram") || dev.starts_with("zram") {
                return None;
            }
            let model = trimmed(&p.join("device/model"));
            let rotational = trimmed(&p.join("queue/rotational"));
            let kind = if dev.starts_with("nvme") {
                "NVMe"
            } else if dev.starts_with("vd") || dev.starts_with("xvd") {
                "Virtual"
            } else if rotational.as_deref() == Some("0") {
                "SSD"
            } else if rotational.as_deref() == Some("1") {
                "HDD"
            } else {
                "Unknown"
            };
            Some(DiskInfo { dev, model, kind })
        })
        .collect()
}

fn read_wireless(path: &Path) -> Vec<WirelessInfo> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .skip(2)
        .filter_map(|line| {
            let (iface, rest) = line.split_once(':')?;
            let mut cols = rest.split_ascii_whitespace();
            let _status = cols.next()?;
            let link = cols.next()?.trim_end_matches('.').parse::<f32>().ok();
            let level = cols.next()?.trim_end_matches('.').parse::<f32>().ok();
            Some(WirelessInfo {
                iface: iface.trim().to_owned(),
                link_quality: link,
                signal_dbm: level,
            })
        })
        .collect()
}

fn is_vpn_iface(name: &str) -> bool {
    name.starts_with("tun")
        || name.starts_with("wg")
        || name.starts_with("tailscale")
        || name.starts_with("tap")
}

fn read_links(net_dir: &Path) -> Vec<NetLinkInfo> {
    let mut entries: Vec<_> = fs::read_dir(net_dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    entries
        .into_iter()
        .filter_map(|p| {
            let iface = p.file_name()?.to_str()?.to_owned();
            if iface == "lo" {
                return None;
            }
            let mac = trimmed(&p.join("address")).filter(|m| m != "00:00:00:00:00:00");
            let state = trimmed(&p.join("operstate")).unwrap_or_default();
            // Tunnel interfaces commonly report `unknown` while active.
            let vpn = is_vpn_iface(&iface);
            let up = state == "up" || (vpn && state == "unknown");
            Some(NetLinkInfo {
                iface,
                mac,
                up,
                vpn,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
