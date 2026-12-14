use std::process::Command;
use tracing::{info, error};

pub fn add_default_routes(tun_name: &str, vpn_gateway_ip: &str) -> Result<(), String> {
    info!("Adding default routes to TUN interface {}", tun_name);

    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("route").args(["delete", "0.0.0.0", "mask", "0.0.0.0"]).output();
        let _ = Command::new("route").args(["add", "0.0.0.0", "mask", "0.0.0.0", vpn_gateway_ip]).output();
    }

    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("ip").args(["route", "add", "default", "dev", tun_name]).output();
    }

    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("route").args(["add", "default", "-interface", tun_name]).output();
    }

    Ok(())
}

pub fn restore_default_routes() {
    info!("Restoring original routing table...");
    
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("route").args(["delete", "0.0.0.0", "mask", "0.0.0.0"]).output();
        // You'd need to fetch the original gateway from the OS
    }
}