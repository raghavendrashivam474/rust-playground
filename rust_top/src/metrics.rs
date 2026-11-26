use std::collections::VecDeque;
use std::time::Duration;
use sysinfo::{ProcessesToUpdate, System};

#[derive(Clone, Copy, PartialEq)]
pub enum SortBy {
    Cpu,
    Memory,
}

pub struct ProcessInfo {
    pub pid: String,
    pub name: String,
    pub cpu: f32,
    pub mem_mb: f64,
}

pub struct SystemSnapshot {
    pub host: String,
    pub os: String,
    pub total_cpu: f32,
    pub used_mem_gb: f32,
    pub total_mem_gb: f32,
    pub mem_percent: f32,
    pub core_usages: Vec<f32>,
    pub processes: Vec<ProcessInfo>,
}

pub struct Monitor {
    sys: System,
    pub cpu_history: VecDeque<f32>,
    pub sort_by: SortBy,
}

impl Monitor {
    pub fn new() -> Self {
        let mut sys = System::new_all().expect("Failed to initialize sysinfo");
        sys.refresh_all();
        std::thread::sleep(Duration::from_millis(200));

        Self {
            sys,
            cpu_history: VecDeque::with_capacity(60),
            sort_by: SortBy::Cpu,
        }
    }

    pub fn refresh(&mut self) {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.sys.refresh_processes(ProcessesToUpdate::All, true);

        if self.cpu_history.len() >= 60 {
            self.cpu_history.pop_front();
        }
        self.cpu_history.push_back(self.sys.global_cpu_usage());
    }

    pub fn snapshot(&self, max_procs: usize) -> SystemSnapshot {
        let used_mem_gb = self.sys.used_memory() as f32 / 1_073_741_824.0;
        let total_mem_gb = self.sys.total_memory() as f32 / 1_073_741_824.0;
        let mem_percent = if total_mem_gb > 0.0 {
            (used_mem_gb / total_mem_gb) * 100.0
        } else {
            0.0
        };

        let core_usages = self.sys.cpus().iter().map(|c| c.usage()).collect();

        let mut raw_procs: Vec<_> = self.sys.processes().values().collect();
        match self.sort_by {
            SortBy::Memory => raw_procs.sort_by(|a, b| b.memory().cmp(&a.memory())),
            SortBy::Cpu => raw_procs.sort_by(|a, b| {
                b.cpu_usage()
                    .partial_cmp(&a.cpu_usage())
                    .unwrap_or(std::cmp::Ordering::Equal)
            }),
        }

        let processes = raw_procs
            .into_iter()
            .take(max_procs)
            .map(|p| ProcessInfo {
                pid: p.pid().to_string(),
                name: p.name().to_string_lossy().chars().take(27).collect(),
                cpu: p.cpu_usage(),
                mem_mb: p.memory() as f64 / 1_048_576.0,
            })
            .collect();

        SystemSnapshot {
            host: System::host_name().unwrap_or_else(|_| "Windows-PC".into()),
            os: System::long_os_version().unwrap_or_else(|_| "Windows".into()),
            total_cpu: self.sys.global_cpu_usage(),
            used_mem_gb,
            total_mem_gb,
            mem_percent,
            core_usages,
            processes,
        }
    }
}
