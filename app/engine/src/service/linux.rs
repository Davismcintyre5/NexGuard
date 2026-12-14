use std::fs;
use std::process::Command;
use tracing::{info, error};

const SERVICE_NAME: &str = "nexguard-engine";

pub fn install() -> Result<(), String> {
    let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
    
    let service_content = format!(
        r#"[Unit]
Description=NexGuard Security Engine
After=network.target

[Service]
Type=simple
ExecStart={}
Restart=always
RestartSec=5
User=root

[Install]
WantedBy=multi-user.target
"#,
        exe_path.to_string_lossy()
    );

    let service_path = format!("/etc/systemd/system/{}.service", SERVICE_NAME);
    if let Err(e) = fs::write(&service_path, service_content) {
        error!("Failed to write systemd service file: {}", e);
        return Err(e.to_string());
    }

    // Reload systemd and enable the service
    let _ = Command::new("systemctl").arg("daemon-reload").status();
    let status = Command::new("systemctl")
        .args(["enable", "--now", SERVICE_NAME])
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() {
        info!("Systemd service installed and started.");
        Ok(())
    } else {
        Err("Failed to enable systemd service".into())
    }
}

pub fn uninstall() -> Result<(), String> {
    let _ = Command::new("systemctl")
        .args(["stop", SERVICE_NAME])
        .status();
    let _ = Command::new("systemctl")
        .args(["disable", SERVICE_NAME])
        .status();

    let service_path = format!("/etc/systemd/system/{}.service", SERVICE_NAME);
    let _ = fs::remove_file(service_path);
    let _ = Command::new("systemctl").arg("daemon-reload").status();

    info!("Systemd service removed.");
    Ok(())
}