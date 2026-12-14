use std::fs;
use std::process::Command;
use tracing::{info, error};

const PLIST_NAME: &str = "ke.co.hdm.nexguard.engine";

pub fn install() -> Result<(), String> {
    let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
    
    let plist_content = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
</dict>
</plist>
"#,
        PLIST_NAME,
        exe_path.to_string_lossy()
    );

    let plist_path = format!("/Library/LaunchDaemons/{}.plist", PLIST_NAME);
    if let Err(e) = fs::write(&plist_path, plist_content) {
        error!("Failed to write launchd plist: {}", e);
        return Err(e.to_string());
    }

    let status = Command::new("launchctl")
        .args(["load", "-w", &plist_path])
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() {
        info!("Launchd service installed and started.");
        Ok(())
    } else {
        Err("Failed to load launchd service".into())
    }
}

pub fn uninstall() -> Result<(), String> {
    let plist_path = format!("/Library/LaunchDaemons/{}.plist", PLIST_NAME);
    
    let _ = Command::new("launchctl")
        .args(["unload", "-w", &plist_path])
        .status();
        
    let _ = fs::remove_file(plist_path);
    
    info!("Launchd service removed.");
    Ok(())
}