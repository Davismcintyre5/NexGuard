use tracing::{info, warn};
use sysinfo::System;

pub async fn monitor_processes() {
    info!("Starting Process Monitor (Hooking new process creation)...");
    let mut sys = System::new_all();
    
    loop {
        sys.refresh_processes();
        
        for (pid, process) in sys.processes() {
            let name = process.name().to_lowercase();
            
            // Check for common LOLBins (Living off the Land Binaries) used by malware
            if name == "powershell.exe" && process.cmd().join(" ").contains("-enc") {
                warn!("Suspicious process execution detected! PID: {}, Command: {:?}", pid, process.cmd());
                // Trigger kill process or alert UI
            }
        }
        
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}