pub mod file_watcher;
pub mod process_hook;

use tokio::task::JoinHandle;
use tracing::info;

/// Starts all background monitoring tasks (File Watchers & Process Hooks).
pub fn start_monitoring_tasks() -> Vec<JoinHandle<()>> {
    info!("Starting AV Monitoring subsystem...");
    let mut handles = Vec::new();

    // 1. Start File System Watcher (Blocking thread)
    let file_handle = tokio::task::spawn_blocking(move || {
        file_watcher::start_os_file_hooks();
    });
    handles.push(file_handle);

    // 2. Start Process Monitor (Async task)
    let process_handle = tokio::spawn(async move {
        process_hook::monitor_processes().await;
    });
    handles.push(process_handle);

    handles
}