# Nimbo 进程资源用量 Implementation Plan

> **For agentic workers:** Execute the steps in order in this session. Keep the existing Vue 3 Composition API and Tauri command patterns.

**Goal:** Show Nimbo's own CPU and resident-memory usage in the existing command action bar, refreshed every five seconds.

**Architecture:** A small Rust resource monitor in Tauri state keeps one `sysinfo::System` instance and refreshes only the current process. A focused Vue status component calls the Tauri command immediately and every five seconds, then renders compact CPU and memory labels next to the current Running/Stopped state.

**Tech Stack:** Vue 3 `<script setup lang="ts">`, Tauri 2 commands, Rust, `sysinfo`.

---

## Files and responsibilities

- Modify `src-tauri/Cargo.toml`: add a `sysinfo` dependency with only required platform features.
- Create `src-tauri/src/metrics.rs`: own the monitor state, serializable usage snapshot, and process-only refresh.
- Modify `src-tauri/src/process.rs`: add one shared monitor to `AppState` and initialize it once.
- Modify `src-tauri/src/commands.rs` and `src-tauri/src/lib.rs`: expose and register the Tauri command.
- Create `src/types/metrics.ts`: define the TypeScript response contract.
- Modify `src/services/tauri.ts`: expose `getAppResourceUsage()`.
- Create `src/components/ResourceUsageStatus.vue`: own the request timer, loading/error fallback, and formatting.
- Modify `src/components/CommandToolbar.vue`: place metrics beside the existing Running/Stopped state.
- Modify `src/style.css`: keep the labels compact and allow them to collapse safely in narrow windows.

## Task 1: Add the native process resource monitor

1. Add `sysinfo` to the Rust dependencies using a release compatible with this repository's Rust toolchain.
2. In `metrics.rs`, define `AppResourceUsage { cpu_percent: Option<f32>, memory_bytes: Option<u64> }` with camelCase serialization.
3. Keep `sysinfo::System`, CPU sample readiness, and the logical CPU divisor together inside a mutex-protected monitor state. Initialize the divisor once with `std::thread::available_parallelism().map_or(1, |value| value.get())`.
4. On each snapshot request, refresh only `Pid::from(std::process::id() as usize)` using process CPU and memory fields. Normalize `Process::cpu_usage()` by the logical CPU divisor and clamp it to 0–100. Return `cpu_percent: None` on the initial sample and `memory_bytes: None` if the process cannot be read.
5. In `commands.rs`, add `get_app_resource_usage` as a Tauri command. Return an unavailable snapshot rather than an error if sampling is unavailable, so the status component can show placeholders without interrupting the app.
6. Add the monitor to `AppState`, initialize it once, register the module and command in `lib.rs`, and verify formatting and Rust compilation.

## Task 2: Add the five-second Vue status component

1. Define `AppResourceUsage` in `src/types/metrics.ts` with nullable `cpuPercent` and `memoryBytes` fields.
2. Add `nimboApi.getAppResourceUsage()` in `src/services/tauri.ts` with the command name `get_app_resource_usage`.
3. In `ResourceUsageStatus.vue`, store the latest successful snapshot in `shallowRef`, request immediately on mount, and start a 5000 ms interval. Guard against overlapping requests. On the first failure show `—`; after a later failure preserve the last successful reading. Clear the interval on unmount.
4. Format CPU to one decimal place and memory bytes as MB with one decimal place; show `—` independently for an unavailable field. Add descriptive `title` text for the displayed measurements.
5. Run `pnpm build` to verify Vue/TypeScript compilation.

## Task 3: Integrate with the command action bar

1. Inspect `CommandToolbar.vue` and place `ResourceUsageStatus` beside the existing Running/Stopped indicator, keeping the status indicator visible.
2. Add responsive styles in `src/style.css` so the labels remain single-line and do not cover the toolbar controls at narrow window widths.
3. Run `cargo fmt --check`, `cargo check` from `src-tauri`, `pnpm build`, and `git diff --check`.
4. Confirm only the expected feature files changed and report the build results. Do not commit or push unless requested.
