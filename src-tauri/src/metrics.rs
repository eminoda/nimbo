use serde::Serialize;
use std::sync::Mutex;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppResourceUsage {
    pub cpu_percent: Option<f32>,
    pub memory_bytes: Option<u64>,
}

struct MonitorState {
    system: Option<System>,
    has_cpu_sample: bool,
}

pub struct ResourceMonitor {
    state: Mutex<MonitorState>,
    logical_cpu_count: f32,
}

impl Default for ResourceMonitor {
    fn default() -> Self {
        Self {
            state: Mutex::new(MonitorState {
                system: System::new().ok(),
                has_cpu_sample: false,
            }),
            logical_cpu_count: std::thread::available_parallelism()
                .map_or(1.0, |count| count.get() as f32),
        }
    }
}

impl ResourceMonitor {
    pub fn snapshot(&self) -> AppResourceUsage {
        let Ok(mut state) = self.state.lock() else {
            return AppResourceUsage::default();
        };

        if state.system.is_none() {
            state.system = System::new().ok();
        }
        let Some(system) = state.system.as_mut() else {
            return AppResourceUsage::default();
        };

        let pid = Pid::from(std::process::id() as usize);
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[pid]),
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );

        let Some(process) = system.process(pid) else {
            return AppResourceUsage::default();
        };

        let cpu_usage = process.cpu_usage();
        let memory_bytes = process.memory();
        let cpu_percent = state
            .has_cpu_sample
            .then(|| (cpu_usage / self.logical_cpu_count).clamp(0.0, 100.0));
        state.has_cpu_sample = true;

        AppResourceUsage {
            cpu_percent,
            memory_bytes: Some(memory_bytes),
        }
    }
}
