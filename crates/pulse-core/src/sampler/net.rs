//! `/proc/net/dev` rates (BL-002): a counter that goes backwards is dropped, not plotted.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Instant;

use crate::clock::{self, Now};
use crate::snapshot::NetSample;

fn parse(text: &str) -> Vec<(String, (u64, u64))> {
    text.lines()
        .filter_map(|l| {
            let (name, rest) = l.split_once(':')?;
            let f: Vec<u64> = rest
                .split_ascii_whitespace()
                .take(9)
                .filter_map(|x| x.parse().ok())
                .collect();
            (f.len() == 9).then(|| (name.trim().to_owned(), (f[0], f[8])))
        })
        .collect()
}

#[derive(Default)]
pub struct NetReader {
    prev: HashMap<String, (u64, u64)>,
    last: HashMap<String, (f64, f64)>,
    at: Option<Instant>,
}

impl NetReader {
    /// `detail` reads each interface's link state; without it `up` is reported as true.
    pub fn read(
        &mut self,
        proc_root: &Path,
        sys_root: &Path,
        now: Now,
        detail: bool,
    ) -> Vec<NetSample> {
        let Ok(text) = fs::read_to_string(proc_root.join("net/dev")) else {
            return Vec::new();
        };
        let stamp = now();
        let secs = clock::secs_between(self.at, stamp);
        self.at = Some(stamp);
        let now = parse(&text);
        let out = now
            .iter()
            .map(|(iface, (rx, tx))| {
                let delta = self.prev.get(iface).and_then(|(prx, ptx)| {
                    let (r, t) = (rx.checked_sub(*prx)?, tx.checked_sub(*ptx)?);
                    (secs > 0.0).then(|| (r as f64 / secs, t as f64 / secs))
                });
                if let Some(rates) = delta {
                    self.last.insert(iface.clone(), rates);
                }
                let (rx_bps, tx_bps) = self.last.get(iface).copied().unwrap_or_default();
                let up = !detail || operstate_up(sys_root, iface);
                NetSample {
                    iface: iface.clone(),
                    rx_bps,
                    tx_bps,
                    up,
                    fresh: delta.is_some(),
                }
            })
            .collect();
        self.prev = now.into_iter().collect();
        self.last.retain(|k, _| self.prev.contains_key(k));
        out
    }
}

/// `unknown` is what loopback and tun devices report; they carry traffic, so count them as up.
fn operstate_up(sys_root: &Path, iface: &str) -> bool {
    fs::read_to_string(sys_root.join("class/net").join(iface).join("operstate"))
        .map(|s| matches!(s.trim(), "up" | "unknown"))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock;

    fn dev(rx: u64, tx: u64) -> String {
        format!("Inter-|   Receive\n face |bytes\n  eth0: {rx} 1 0 0 0 0 0 0 {tx} 1 0 0 0 0 0 0\n")
    }

    #[test]
    fn rates_divide_by_measured_dt_and_a_reset_is_not_fresh() {
        // TC-004: 1300 bytes in 1.3 s is 1000 B/s; the reset sample must not go negative.
        let dir = std::env::temp_dir().join(format!("pulse-net-{}", std::process::id()));
        fs::create_dir_all(dir.join("net")).unwrap();
        let put = |s: String| fs::write(dir.join("net/dev"), s).unwrap();
        let mut r = NetReader::default();
        let mut at = clock::scripted(Instant::now(), &[0.0, 1.3, 2.3]);
        put(dev(1000, 5000));
        assert!(!r.read(&dir, &dir, &mut at, false)[0].fresh);
        put(dev(2300, 5650));
        let n = &r.read(&dir, &dir, &mut at, false)[0];
        assert!(n.fresh && (n.rx_bps - 1000.0).abs() < 1e-9 && (n.tx_bps - 500.0).abs() < 1e-9);
        put(dev(10, 10));
        let reset = &r.read(&dir, &dir, &mut at, false)[0];
        assert!(!reset.fresh);
        assert_eq!((reset.rx_bps, reset.tx_bps), (n.rx_bps, n.tx_bps));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn interfaces_appear_and_disappear() {
        let dir = std::env::temp_dir().join(format!("pulse-net2-{}", std::process::id()));
        fs::create_dir_all(dir.join("net")).unwrap();
        let mut r = NetReader::default();
        fs::write(dir.join("net/dev"), dev(1, 1)).unwrap();
        assert_eq!(r.read(&dir, &dir, &mut Instant::now, false).len(), 1);
        fs::write(dir.join("net/dev"), "h\nh\n").unwrap();
        assert!(r.read(&dir, &dir, &mut Instant::now, false).is_empty());
        fs::write(dir.join("net/dev"), dev(500, 500)).unwrap();
        assert!(
            !r.read(&dir, &dir, &mut Instant::now, false)[0].fresh,
            "a returning interface starts over"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn real_fixture_lists_every_interface() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let n = NetReader::default().read(
            &root.join("proc"),
            &root.join("sys"),
            &mut Instant::now,
            true,
        );
        assert!(n.iter().any(|i| i.iface == "lo" && i.up));
        assert!(n.len() >= 2);
    }
}
