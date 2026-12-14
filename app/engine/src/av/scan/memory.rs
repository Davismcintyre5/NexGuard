use sysinfo::{System, Process};
use tracing::{info, warn};
use crate::av::engine::signature::SignatureEngine;

pub async fn run() -> u64 {
    info!("Starting Memory Scan...");
    let mut sys = System::new_all();
    sys.refresh_all();
    let mut threats = 0;
    let engine = SignatureEngine::new();

    for (pid, process) in sys.processes() {
        // Check if process executable name is suspicious (e.g., masquerading as svchost.exe in wrong dir)
        if let Some(exe_path) = process.exe() {
            if is_masquerading(process, exe_path) {
                warn!("Suspicious process detected in memory: {} ({:?})", process.name(), exe_path);
                threats += 1;
            }
            
            // Hash the executable on disk to see if it's a known virus
            if let Some(_threat) = engine.scan_file(exe_path).await {
                threats += 1;
            }
        }
    }

    info!("Memory Scan complete. Found {} threats.", threats);
    threats
}

fn is_masquerading(process: &Process, exe_path: &std::path::Path) -> bool {
    let name = process.name().to_lowercase();
    // If it's named svchost.exe but running from Downloads or Temp
    if name == "svchost.exe" || name == "lsass.exe" {
        let path_str = exe_path.to_string_lossy().to_lowercase();
        if !path_str.contains("system32") && !path_str.contains("syswow64") {
            return true;
        }
    }
    false
}