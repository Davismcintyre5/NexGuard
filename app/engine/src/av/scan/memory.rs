use sysinfo::System;
use tracing::{info, warn};
use crate::av::engine::signature::SignatureEngine;

pub async fn run() -> u64 {
    info!("Starting Memory Scan...");
    let mut sys = System::new_all();
    sys.refresh_all();
    let mut threats = 0;
    let engine = SignatureEngine::new();

    for (_pid, process) in sys.processes() {
        if let Some(exe_path) = process.exe() {
            if let Some(_threat) = engine.scan_file(exe_path).await {
                threats += 1;
            }
        }
    }

    info!("Memory Scan complete. Found {} threats.", threats);
    threats
}