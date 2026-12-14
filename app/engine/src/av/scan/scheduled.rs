use tracing::{info, error};
use std::process::Command;

pub async fn schedule_daily_scan() {
    info!("Registering daily scheduled scan with OS...");

    #[cfg(target_os = "windows")]
    {
        let exe_path = std::env::current_exe().unwrap_or_default();
        let status = Command::new("schtasks")
            .args([
                "/Create", "/SC", "DAILY", "/TN", "NexGuardDailyScan",
                "/TR", &format!("\"{}\" --scan full", exe_path.to_string_lossy()),
                "/ST", "03:00", "/F"
            ])
            .status();

        if status.map(|s| s.success()).unwrap_or(false) {
            info!("Windows scheduled task created successfully.");
        } else {
            error!("Failed to create Windows scheduled task.");
        }
    }

    #[cfg(target_os = "linux")]
    {
        // Create a systemd timer or cron job
        let cron_job = "0 3 * * * /usr/bin/nexguard-engine --scan full\n";
        if let Ok(current) = std::fs::read_to_string("/etc/crontab") {
            if !current.contains("nexguard-engine") {
                let _ = std::fs::OpenOptions::new()
                    .append(true)
                    .open("/etc/crontab")
                    .and_then(|mut f| std::io::Write::write_all(&mut f, cron_job.as_bytes()));
            }
        }
    }
}