use std::fs;
use std::path::Path;

use super::*;

fn put(path: &Path, body: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, body).unwrap();
}

#[test]
fn reads_hardware_wifi_mac_and_vpn_from_fixtures() {
    let root = std::env::temp_dir().join(format!("pulse-sysinfo-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let (proc_r, sys_r, etc_r) = (root.join("proc"), root.join("sys"), root.join("etc"));

    put(
        &proc_r.join("cpuinfo"),
        "processor\t: 0\nmodel name\t: Test CPU 1234\n",
    );
    put(&proc_r.join("sys/kernel/osrelease"), "6.12.1-test\n");
    put(
        &proc_r.join("net/wireless"),
        "Inter-| sta-|   Quality\n face | tus | link level noise\n wlan0: 0000   58.  -52.  -256\n",
    );
    put(
        &etc_r.join("os-release"),
        "NAME=NixOS\nPRETTY_NAME=\"NixOS 25.11\"\n",
    );
    put(&sys_r.join("devices/virtual/dmi/id/sys_vendor"), "LENOVO\n");
    put(
        &sys_r.join("devices/virtual/dmi/id/product_name"),
        "To be filled by O.E.M.\n",
    );
    put(&sys_r.join("block/nvme0n1/device/model"), "FAST NVME 1TB\n");
    put(&sys_r.join("block/nvme0n1/queue/rotational"), "0\n");
    put(&sys_r.join("block/loop0/queue/rotational"), "0\n");
    put(&sys_r.join("class/net/lo/address"), "00:00:00:00:00:00\n");
    put(
        &sys_r.join("class/net/wlan0/address"),
        "aa:bb:cc:dd:ee:ff\n",
    );
    put(&sys_r.join("class/net/wlan0/operstate"), "up\n");
    put(
        &sys_r.join("class/net/tailscale0/address"),
        "00:00:00:00:00:00\n",
    );
    put(&sys_r.join("class/net/tailscale0/operstate"), "unknown\n");

    let info = read(&proc_r, &sys_r, &etc_r);
    assert_eq!(info.cpu_model.as_deref(), Some("Test CPU 1234"));
    assert_eq!(info.manufacturer.as_deref(), Some("LENOVO"));
    assert_eq!(info.product_name, None, "placeholder DMI value is dropped");
    assert_eq!(info.kernel.as_deref(), Some("6.12.1-test"));
    assert_eq!(info.os_name.as_deref(), Some("NixOS 25.11"));
    assert_eq!(
        info.disks,
        vec![DiskInfo {
            dev: "nvme0n1".into(),
            model: Some("FAST NVME 1TB".into()),
            kind: "NVMe",
        }]
    );
    assert_eq!(
        info.wireless,
        vec![WirelessInfo {
            iface: "wlan0".into(),
            link_quality: Some(58.0),
            signal_dbm: Some(-52.0),
        }]
    );
    assert_eq!(
        info.links,
        vec![
            NetLinkInfo {
                iface: "tailscale0".into(),
                mac: None,
                up: true,
                vpn: true,
            },
            NetLinkInfo {
                iface: "wlan0".into(),
                mac: Some("aa:bb:cc:dd:ee:ff".into()),
                up: true,
                vpn: false,
            },
        ]
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn missing_roots_return_empty_system_info() {
    let missing = Path::new("/nonexistent-pulse-sysinfo-test");
    assert_eq!(read(missing, missing, missing), SystemInfo::default());
}
