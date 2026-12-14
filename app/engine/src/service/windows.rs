use std::process::Command;
use tracing::{info, error};

const SERVICE_NAME: &str = "NexGuardEngine";

pub fn install() -> Result<(), String> {
    let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
    
    // Create the service
    let status = Command::new("sc.exe")
        .args([
            "create", SERVICE_NAME,
            "binPath=", &exe_path.to_string_lossy(),
            "start=", "auto",
            "DisplayName=", "NexGuard Security Engine"
        ])
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() {
        info!("Windows Service created successfully.");
        
        // Start the service immediately
        let _ = Command::new("sc.exe")
            .args(["start", SERVICE_NAME])
            .status();
            
        Ok(())
    } else {
        error!("Failed to create Windows Service.");
        Err("Failed to create Windows Service".into())
    }
}

pub fn uninstall() -> Result<(), String> {
    // Stop the service first
    let _ = Command::new("sc.exe")
        .args(["stop", SERVICE_NAME])
        .status();

    // Delete the service
    let status = Command::new("sc.exe")
        .args(["delete", SERVICE_NAME])
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() {
        info!("Windows Service deleted successfully.");
        Ok(())
    } else {
        Err("Failed to delete Windows Service".into())
    }
}