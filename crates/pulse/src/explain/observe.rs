//! Takes the samples of the window with the same engine the card uses.

use std::time::Duration;

use pulse_core::diag::cgroup_probe::Prober;
use pulse_core::diag::{Diagnoser, Diagnosis, Roots, read_sample};

const STEP: Duration = Duration::from_secs(2);

pub fn window(secs: u32) -> Diagnosis {
    let roots = Roots::system();
    let mut prober = Prober::default();
    let mut engine = Diagnoser::default();
    let samples = secs / 2 + 1;
    let mut last = Diagnosis::default();
    for i in 0..samples {
        if i > 0 {
            std::thread::sleep(STEP);
        }
        last = engine.push(read_sample(&roots, &mut prober));
    }
    last
}
