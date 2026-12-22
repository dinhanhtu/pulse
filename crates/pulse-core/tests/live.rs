//! B-2 tolerances against independent readings of the live host over one shared window:
//! CPU +-1 pp, memory and disk +-1 % of total, network +-5 %. Numbers are printed (--nocapture).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;
use std::time::Duration;

use pulse_core::sampler::{Sampler, SamplerConfig};

/// (busy, total) jiffies from the first line of /proc/stat, summed independently of the core:
/// guest columns are skipped because the kernel already counts them inside user/nice.
fn cpu_jiffies() -> (u64, u64) {
    let s = std::fs::read_to_string("/proc/stat").unwrap();
    let f: Vec<u64> = s
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .skip(1)
        .take(8)
        .map(|v| v.parse().unwrap())
        .collect();
    let busy = f[0] + f[1] + f[2] + f[5] + f[6] + f[7];
    (busy, busy + f[3] + f[4])
}

fn lo_bytes() -> (u64, u64) {
    let s = std::fs::read_to_string("/proc/net/dev").unwrap();
    let l = s
        .lines()
        .find(|l| l.trim_start().starts_with("lo:"))
        .unwrap();
    let f: Vec<u64> = l
        .split(':')
        .nth(1)
        .unwrap()
        .split_whitespace()
        .map(|v| v.parse().unwrap())
        .collect();
    (f[0], f[8])
}

fn run(cmd: &str, args: &[&str]) -> String {
    let out = Command::new(cmd)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("{cmd}: {e}"));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn within(name: &str, got: f64, want: f64, tol: f64) {
    eprintln!(
        "{name}: pulse={got:.3} independent={want:.3} diff={:.3} tol={tol}",
        got - want
    );
    assert!((got - want).abs() <= tol, "{name}: {got} vs {want}");
}

#[test]
fn live_readings_match_independent_ones() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let sink = std::thread::spawn(move || {
        let mut buf = vec![0u8; 1 << 16];
        let mut c = listener.accept().unwrap().0;
        while c.read(&mut buf).map(|n| n > 0).unwrap_or(false) {}
    });
    // `new` primes its counters last, so the independent baseline is taken right after it:
    // taken before, the first read of the slow sensors (tens of ms) would shift the window.
    let mut s = Sampler::new(SamplerConfig::default()).unwrap();
    let (c0, n0) = (cpu_jiffies(), lo_bytes());
    let mut tx = TcpStream::connect(addr).unwrap();
    let chunk = vec![7u8; 1 << 16];
    let started = std::time::Instant::now();
    while started.elapsed() < Duration::from_millis(1500) {
        tx.write_all(&chunk).unwrap();
        std::thread::sleep(Duration::from_millis(2));
    }
    let snap = s.sample();
    let (c1, n1) = (cpu_jiffies(), lo_bytes());
    drop(tx);
    sink.join().unwrap();

    let want = (c1.0 - c0.0) as f64 / (c1.1 - c0.1) as f64 * 100.0;
    within("cpu total %", snap.cpu.total_pct as f64, want, 1.0);

    let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap();
    let kb = |k: &str| -> f64 {
        meminfo
            .lines()
            .find_map(|l| {
                l.strip_prefix(k)?
                    .trim_start_matches(':')
                    .split_whitespace()
                    .next()?
                    .parse()
                    .ok()
            })
            .unwrap()
    };
    let total = kb("MemTotal") * 1024.0;
    let free_used: f64 = run("free", &["-b"])
        .lines()
        .find(|l| l.starts_with("Mem:"))
        .unwrap()
        .split_whitespace()
        .nth(2)
        .unwrap()
        .parse()
        .unwrap();
    within(
        "mem used % of total (vs free -b)",
        snap.mem.used as f64 / total * 100.0,
        free_used / total * 100.0,
        1.0,
    );

    let df = run("df", &["-B1", "--output=target,size,used", "/"]);
    let row: Vec<&str> = df.lines().nth(1).unwrap().split_whitespace().collect();
    let fs = snap.fs.iter().find(|f| f.mount == "/").expect("fs for /");
    let dsize: f64 = row[1].parse().unwrap();
    within(
        "fs / used % of total (vs df)",
        fs.used as f64 / fs.total as f64 * 100.0,
        row[2].parse::<f64>().unwrap() / dsize * 100.0,
        1.0,
    );
    within(
        "fs / total bytes rel. diff %",
        (fs.total as f64 - dsize).abs() / dsize * 100.0,
        0.0,
        1.0,
    );

    let lo = snap.nets.iter().find(|n| n.iface == "lo").expect("lo");
    let secs = snap.dt.as_secs_f64();
    let (rx, tx_d) = ((n1.0 - n0.0) as f64, (n1.1 - n0.1) as f64);
    within(
        "lo rx bytes rel. diff %",
        ((lo.rx_bps * secs) - rx).abs() / rx * 100.0,
        0.0,
        5.0,
    );
    within(
        "lo tx bytes rel. diff %",
        ((lo.tx_bps * secs) - tx_d).abs() / tx_d * 100.0,
        0.0,
        5.0,
    );
}
