use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    sync::Mutex,
};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppResourceUsage {
    pub cpu_percent: Option<f32>,
    pub memory_bytes: Option<u64>,
    pub main_cpu_percent: Option<f32>,
    pub main_memory_bytes: Option<u64>,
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
        // Discover descendants, including terminal commands and WebView processes.
        // Only collect CPU and memory counters for the resulting process tree.
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing(),
        );
        if system.process(pid).is_none() {
            return AppResourceUsage::default();
        }
        let mut children: HashMap<Pid, Vec<Pid>> = HashMap::new();
        for (&child, process) in system.processes() {
            if let Some(parent) = process.parent() {
                children.entry(parent).or_default().push(child);
            }
        }
        let mut seen = HashSet::new();
        let mut pending = vec![pid];
        while let Some(current) = pending.pop() {
            if seen.insert(current) {
                if let Some(descendants) = children.get(&current) {
                    pending.extend(descendants.iter().copied());
                }
            }
        }
        let process_ids: Vec<_> = seen.into_iter().collect();
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&process_ids),
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );

        let Some(main_process) = system.process(pid) else {
            return AppResourceUsage::default();
        };
        let normalize_cpu = |usage: f32| (usage / self.logical_cpu_count).clamp(0.0, 100.0);
        let main_cpu = normalize_cpu(main_process.cpu_usage());
        let main_memory = main_process.memory();
        let (cpu_usage, memory_bytes) = process_ids
            .iter()
            .filter_map(|id| system.process(*id))
            .fold((0.0, 0_u64), |(cpu, memory), process| {
                (
                    cpu + process.cpu_usage(),
                    memory.saturating_add(process.memory()),
                )
            });
        let cpu_percent = state.has_cpu_sample.then(|| normalize_cpu(cpu_usage));
        let main_cpu_percent = state.has_cpu_sample.then_some(main_cpu);
        state.has_cpu_sample = true;

        AppResourceUsage {
            cpu_percent,
            memory_bytes: Some(memory_bytes),
            main_cpu_percent,
            main_memory_bytes: Some(main_memory),
        }
    }
}
