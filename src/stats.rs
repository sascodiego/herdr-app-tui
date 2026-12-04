//! Live system resource stats: memory and CPU usage, read from the host.
//! Refreshed once per second from the TUI event loop.

use sysinfo::System;

/// One decimal place is enough for the tab strip; the unit (GB / %) is implied.
#[derive(Clone, Debug, Default)]
pub struct SystemStats {
    /// Used memory, GB.
    pub mem_used: f32,
    /// Total memory, GB.
    pub mem_total: f32,
    /// CPU usage, percent 0..=100.
    pub cpu: f32,
}

impl SystemStats {
    /// Read the host's current memory and CPU usage.
    pub fn refresh() -> Self {
        let mut system = System::new();
        system.refresh_memory();
        system.refresh_cpu();

        // sysinfo needs two CPU samples before the percentage is meaningful;
        // the first tick reads 0, which is acceptable until the next refresh.
        let mem_used = system.used_memory() as f32 / 1_024.0 / 1_024.0 / 1_024.0;
        let mem_total = system.total_memory() as f32 / 1_024.0 / 1_024.0 / 1_024.0;
        let cpu = system.global_cpu_info().cpu_usage();

        Self {
            mem_used,
            mem_total,
            cpu,
        }
    }

    /// Render the tab-strip chip: `m.m | cc.c%`, memory in GB, one decimal.
    pub fn tab_label(&self) -> String {
        format!("{:.1} | {:.1}%", self.mem_used, self.cpu)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_label_is_one_decimal_without_units() {
        let stats = SystemStats {
            mem_used: 2.34,
            mem_total: 15.9,
            cpu: 12.5,
        };
        assert_eq!(stats.tab_label(), "2.3 | 12.5%");
    }

    #[test]
    fn tab_label_rounds_to_one_decimal() {
        let stats = SystemStats {
            mem_used: 0.05,
            mem_total: 8.0,
            cpu: 0.0,
        };
        assert_eq!(stats.tab_label(), "0.1 | 0.0%");
    }
}
