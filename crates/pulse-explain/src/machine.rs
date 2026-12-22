//! The two facts about the machine that the prompt may state: logical CPUs and memory in GiB.

use crate::input::Machine;

/// `MemTotal` in `/proc/meminfo` is in kB; rounded to the nearest GiB, at least 1.
pub fn mem_gib(meminfo: &str) -> u16 {
    let kb: u64 = meminfo
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:"))
        .and_then(|v| v.split_whitespace().next())
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let gib = (kb + (1 << 19)) >> 20;
    u16::try_from(gib.max(1)).unwrap_or(u16::MAX)
}

pub fn read() -> Machine {
    let cpus = std::thread::available_parallelism().map_or(1, usize::from);
    let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    Machine {
        cpus: u16::try_from(cpus).unwrap_or(u16::MAX),
        mem_gib: mem_gib(&meminfo),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_is_rounded_to_whole_gib() {
        assert_eq!(mem_gib("MemTotal:       16318464 kB\nMemFree: 1 kB\n"), 16);
        assert_eq!(mem_gib("MemTotal: 1572864 kB\n"), 2);
        assert_eq!(mem_gib("MemTotal: 1048576 kB\n"), 1);
    }

    #[test]
    fn unreadable_memory_still_gives_at_least_one() {
        assert_eq!(mem_gib(""), 1);
        assert_eq!(mem_gib("MemTotal: lots kB\n"), 1);
    }

    #[test]
    fn this_machine_has_a_cpu_and_memory() {
        let m = read();
        assert!(m.cpus >= 1 && m.mem_gib >= 1);
    }
}
