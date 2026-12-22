use std::time::Duration;

pub struct Opts {
    pub ease: Duration,
    pub cap: Option<Duration>,
    pub step_collapsed: bool,
    pub toggle: Option<Duration>,
    pub log_frames: bool,
}

pub fn opts() -> Opts {
    let args: Vec<String> = std::env::args().collect();
    let num = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1)?.parse::<u64>().ok())
    };
    Opts {
        ease: Duration::from_millis(num("--ease-ms").unwrap_or(350)),
        cap: num("--cap-fps")
            .filter(|f| *f > 0)
            .map(|f| Duration::from_micros(1_000_000 / f)),
        step_collapsed: args.iter().any(|a| a == "--step-collapsed"),
        toggle: num("--toggle-secs").map(Duration::from_secs),
        log_frames: args.iter().any(|a| a == "--log-frames"),
    }
}
