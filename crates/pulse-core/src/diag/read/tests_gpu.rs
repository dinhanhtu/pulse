use super::tests::{proc, sys};
use super::*;
use crate::diag::avail::{Avail, Source};
use crate::diag::types::GpuDriver;

#[test]
fn gpu_reads_busy_for_amdgpu_and_clock_for_i915() {
    let a = gpu::read(&sys("amd-gpu")).ok().cloned().unwrap();
    assert_eq!((a.driver, a.busy_pct), (GpuDriver::Amdgpu, Some(97.0)));
    let i = gpu::read(&sys("intel-gpu")).ok().cloned().unwrap();
    assert_eq!(
        (i.driver, i.busy_pct, i.cur_mhz, i.max_mhz),
        (GpuDriver::I915, None, Some(1200), Some(1250))
    );
}

#[test]
fn gpu_other_drivers_are_not_read() {
    assert_eq!(gpu::read(&sys("calm")), Avail::Unavailable(Source::Gpu));
}

#[test]
fn drivers_list_name_version_and_use_count() {
    let d = drivers::read(&proc("calm"), &sys("calm"));
    assert_eq!(d.modules.len(), 3);
    let a = d.modules.iter().find(|m| m.name == "mod-a").unwrap();
    assert_eq!((a.version.as_deref(), a.used_by), (Some("1.2.3"), 2));
    assert!(
        d.modules
            .iter()
            .find(|m| m.name == "mod-b")
            .unwrap()
            .version
            .is_none()
    );
}
