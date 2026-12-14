use tracing::{info, warn};
use std::process::Command;

pub fn check_wifi_trust() -> bool {
    // In a real app, you use the OS APIs to get the current SSID
    // and check if it's in the "Trusted Networks" list in SQLite.
    
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("netsh").args(["wlan", "show", "interfaces"]).output();
        if let Ok(out) = output {
            let text = String::from_utf8_lossy(&out.stdout);
            if text.contains("SSID") {
                // Extract SSID and check against trusted list
                return false; // Treat as untrusted for now
            }
        }
    }
    
    true
}

pub async fn auto_connect_if_needed(vpn_conn: &mut crate::vpn::client::connect::VpnConnection) {
    if !check_wifi_trust() && !vpn_conn.is_connected {
        warn!("Untrusted Wi-Fi detected! Auto-connecting to VPN...");
        // Call vpn_conn.connect()
    }
}