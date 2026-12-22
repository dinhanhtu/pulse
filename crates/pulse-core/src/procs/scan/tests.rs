use super::*;

fn fake(dir: &Path, pid: u32, comm: &str, ticks: u64, flags: u64) {
    let d = dir.join(pid.to_string());
    fs::create_dir_all(&d).unwrap();
    // fields 3..: state ppid pgrp session tty tpgid flags minflt cminflt majflt cmajflt utime stime ...
    let line =
        format!("{pid} ({comm}) S 1 1 1 0 -1 {flags} 0 0 0 0 {ticks} 0 0 0 20 5 1 0 777 0 100 0\n");
    fs::write(d.join("stat"), line).unwrap();
    fs::write(d.join("cgroup"), "0::/user.slice/app.service\n").unwrap();
    fs::write(d.join("cmdline"), "app\0--flag\0").unwrap();
    fs::write(d.join("status"), "Name:\tx\nUid:\t1000\t1000\t1000\t1000\n").unwrap();
}

#[test]
fn names_with_spaces_and_parens_parse_and_cpu_is_tick_delta_over_its_own_reads() {
    // TC-020, CT-001 1.2: 125 ticks at 100 Hz between two reads 2.5 s apart (a slow cycle) is
    // 50 %; the same ticks over a 1 s cycle would read 125 %.
    let dir = std::env::temp_dir().join(format!("pulse-scan-{}", std::process::id()));
    fake(&dir, 10, "we ird) (name", 100, 0);
    let mut s = Scanner::with_units(100, 4096);
    let mut at = crate::clock::scripted(Instant::now(), &[0.0, 2.5]);
    assert_eq!(s.scan(&dir, &mut at)[0].cpu_pct, 0.0);
    fake(&dir, 10, "we ird) (name", 225, 0);
    let p = &s.scan(&dir, &mut at)[0];
    assert_eq!(
        (p.name.as_str(), p.uid, p.rss, p.nice, p.start_ticks),
        ("we ird) (name", 1000, 100 * 4096, 5, 777)
    );
    assert_eq!(p.cmdline, "app --flag");
    assert!((p.cpu_pct - 50.0).abs() < 0.01, "{}", p.cpu_pct);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn vanished_unreadable_and_kernel_entries_are_skipped_and_the_cache_is_pruned() {
    let dir = std::env::temp_dir().join(format!("pulse-scan2-{}", std::process::id()));
    fake(&dir, 10, "a", 1, 0);
    fake(&dir, 11, "kworker", 1, PF_KTHREAD);
    fs::create_dir_all(dir.join("12")).unwrap(); // listed but stat missing: vanished mid-scan
    fs::create_dir_all(dir.join("self")).unwrap();
    let mut s = Scanner::with_units(100, 4096);
    assert_eq!(
        s.scan(&dir, &mut Instant::now)
            .iter()
            .map(|p| p.pid)
            .collect::<Vec<_>>(),
        [10]
    );
    assert_eq!(s.cached(), 1);
    fs::remove_dir_all(dir.join("10")).unwrap();
    assert!(s.scan(&dir, &mut Instant::now).is_empty());
    assert_eq!(s.cached(), 0);
    assert_eq!(s.scans(), 2);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn real_fixture_process_scans() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/proc");
    let p = Scanner::with_units(100, 4096).scan(&root, &mut Instant::now);
    assert_eq!(
        (p.len(), p[0].pid, p[0].name.as_str(), p[0].rss),
        (1, 1, "systemd", 3745 * 4096)
    );
}
