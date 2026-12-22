//! Closed classes for names that must not leave the machine (CT-007 sends classes, never names).

use super::finding::IrqClass;
use super::types::DeviceClass;

impl DeviceClass {
    pub fn of(dev: &str) -> Self {
        if dev.starts_with("nvme") {
            Self::Nvme
        } else if dev.starts_with("sd") || dev.starts_with("hd") {
            Self::Sata
        } else if dev.starts_with("mmcblk") {
            Self::Mmc
        } else if dev.starts_with("vd") || dev.starts_with("xvd") {
            Self::Virtual
        } else {
            Self::Other
        }
    }
}

impl IrqClass {
    /// By keywords in the device label of `/proc/interrupts` (the last column).
    pub fn of(label: &str) -> Self {
        let l = label.to_ascii_lowercase();
        let has = |ks: &[&str]| ks.iter().any(|k| l.contains(k));
        if has(&["nvme", "ahci", "storage", "scsi", "sdhci"]) {
            Self::Storage
        } else if has(&["iwl", "wlan", "wifi", "ath", "mt76", "brcm"]) {
            Self::Wireless
        } else if has(&["eth", "enp", "eno", "net", "igb", "e1000", "r8169", "mlx"]) {
            Self::Network
        } else if has(&["i915", "amdgpu", "drm", "gpu", "nouveau"]) {
            Self::Gpu
        } else if has(&["timer", "loc", "rtc", "hpet"]) {
            Self::Timer
        } else {
            Self::Other
        }
    }
}
