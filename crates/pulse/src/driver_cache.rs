//! FR-036: pulse writes no file but `ui.toml`. The GPU driver under wgpu (Mesa, NVIDIA) keeps an
//! on-disk shader cache in the user's cache directory, written by pulse's own process. The only
//! switch is an environment variable read when the driver loads, and a running process cannot
//! set one without `unsafe`, so the window re-executes itself once with the variables set.

use std::os::unix::process::CommandExt;
use std::process::Command;

/// Variable and the value that turns that driver's disk cache off.
const OFF: [(&str, &str); 3] = [
    ("MESA_SHADER_CACHE_DISABLE", "true"),
    ("MESA_GLSL_CACHE_DISABLE", "true"),
    ("__GL_SHADER_DISK_CACHE", "0"),
];

/// The variables that are not yet set to their "off" value; a user's `false` counts as missing.
fn missing(get: impl Fn(&str) -> Option<String>) -> Vec<(&'static str, &'static str)> {
    OFF.iter()
        .filter(|(k, v)| get(k).as_deref() != Some(*v))
        .copied()
        .collect()
}

/// Does not return when the re-execution happens. A failure to re-execute is reported and the
/// window starts anyway, with the driver cache on: a monitor that cannot start is worse.
pub fn reexec_with_caches_off() {
    let missing = missing(|k| std::env::var(k).ok());
    if missing.is_empty() {
        return;
    }
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => return eprintln!("pulse: cannot turn the GPU shader cache off: {e}"),
    };
    let err = Command::new(exe)
        .args(std::env::args_os().skip(1))
        .envs(missing)
        .exec();
    eprintln!("pulse: cannot turn the GPU shader cache off: {err}");
}

#[cfg(test)]
mod tests;
