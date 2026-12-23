# Idea: Local system, hardware, Wi-Fi, MAC, and VPN details

Status: idea capture.

## Problem

`pulse` shows live utilization and pressure, but not static hardware/OS identity or link state that users commonly check alongside them: CPU model, system manufacturer, kernel/OS, disk model/type, Wi-Fi signal strength, SSID, MAC address, and whether a VPN tunnel is up.

## Goal

Add a calm, read-only, unprivileged view of local machine and link details in `pulse-core` + `pulse-scene` (accessible in both front ends and `pulse status --json`) while staying strictly offline and respecting `scripts/privacy-allow.txt`.

## Scope

- **Static system & hardware info** (read once at startup or when card opens — zero idle cost):
  - CPU model / type and core count from `/proc/cpuinfo` (`model name`).
  - System manufacturer / model from `/sys/devices/virtual/dmi/id/{sys_vendor,product_name}` (omit when unreadable).
  - Kernel version from `/proc/sys/kernel/osrelease` and OS name from `/etc/os-release` (`PRETTY_NAME`).
  - RAM total from `/proc/meminfo` (note: RAM type/speed via DMI/SMBIOS typically requires root, so omit unless exposed unprivileged).
  - Disk info per block device from `/sys/block/*/device/{model,vendor}` and `/sys/block/*/queue/rotational` (NVMe/SSD/HDD).
- **Network link details** (from existing `/sys/class/net` and `/proc/net/wireless` when present):
  - Wi-Fi signal strength (dBm / link quality) from `/proc/net/wireless`.
  - MAC address from `/sys/class/net/<iface>/address` (masked or omitted in any public/scrubbed export).
  - VPN status: detect active virtual tunnel interfaces (`tun*`, `wg*`, `tailscale*`, `tap*`) that are `up` / `LOWER_UP` in `/sys/class/net/` (no daemon queries, no network calls).
  - **Wi-Fi SSID (open decision)**: Linux does not expose the SSID in `/proc` or `/sys`. Reading it requires either an `nl80211` netlink socket or shelling out to `iw`/`nmcli`, both of which need explicit privacy/allow-list review before implementing.
- Gracefully omit any absent or unreadable field; never panic or display placeholders.
- Keep all reading in `pulse-core` and formatting/wording in `pulse-scene`.

## Constraints

- **No root, no privileged helpers** (CT-001).
- **No internet sockets, no telemetry** (FR-036 / `scripts/privacy-strace.sh`).
- **Scrubbing rule**: SSID, MAC address, hostname, and vendor/serial details must **never** be forwarded to `pulse explain` prompts (CT-007).
- Any newly read path under `/proc`, `/sys`, or `/etc/os-release` must be added to `scripts/privacy-allow.txt` and pass `scripts/privacy-check.sh`.
- Preserve `<= 200` line limit per `.rs` file (`scripts/check-lines.sh`).
