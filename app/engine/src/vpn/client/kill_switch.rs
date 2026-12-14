use tracing::{warn, info};
use std::process::Command;

pub fn enable_kill_switch(vpn_server_ip: &str) {
    warn!("VPN DROPPED! Activating Kill Switch to block all traffic except to {}", vpn_server_ip);

    #[cfg(target_os = "linux")]
    {
        // Block all outbound
        let _ = Command::new("iptables").args(["-I", "OUTPUT", "-j", "DROP"]).output();
        // Allow connection to the VPN server so it can reconnect
        let _ = Command::new("iptables").args(["-I", "OUTPUT", "-d", vpn_server_ip, "-j", "ACCEPT"]).output();
    }

    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("netsh").args(["advfirewall", "set", "allprofiles", "firewallpolicy", "blockinbound,blockoutbound"]).output();
        // Add exception for VPN IP
        let _ = Command::new("netsh").args(["advfirewall", "firewall", "add", "rule", "name=NexGuardVPN", "dir=out", "action=allow", "remoteip=", vpn_server_ip]).output();
    }
}

pub fn disable_kill_switch() {
    info!("Deactivating Kill Switch. Restoring internet access.");
    
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("iptables").args(["-D", "OUTPUT", "-j", "DROP"]).output();
        let _ = Command::new("iptables").args(["-D", "OUTPUT", "-d", vpn_server_ip_placeholder(), "-j", "ACCEPT"]).output();
    }

    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("netsh").args(["advfirewall", "set", "allprofiles", "firewallpolicy", "blockinbound,allowoutbound"]).output();
        let _ = Command::new("netsh").args(["advfirewall", "firewall", "delete", "rule", "name=NexGuardVPN"]).output();
    }
}

#[cfg(target_os = "linux")]
fn vpn_server_ip_placeholder() -> &'static str { "1.1.1.1" } // Should be dynamically passed