use std::process::Command;
use tracing::info;

pub fn set_vpn_dns(dns_ip: &str) {
    info!("Setting DNS to {} to prevent leaks", dns_ip);

    #[cfg(target_os = "windows")]
    {
        // Get the active VPN adapter name (e.g., "NexGuard VPN")
        let _ = Command::new("netsh").args([
            "interface", "ipv4", "set", "dnsservers",
            "name=NexGuard VPN", // This needs to be dynamic
            "source=static",
            &format!("address={}", dns_ip),
            "register=primary"
        ]).output();
    }

    #[cfg(target_os = "linux")]
    {
        // Overwrite /etc/resolv.conf with the VPN's DNS
        let _ = std::fs::write("/etc/resolv.conf", format!("nameserver {}\n", dns_ip));
    }
}