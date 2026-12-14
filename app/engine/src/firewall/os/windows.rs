use std::process::Command;
use tracing::{info, error};
use crate::firewall::FirewallRule;

pub fn apply_rules(rules: &[FirewallRule]) -> Result<(), String> {
    info!("Applying Windows Firewall rules via netsh...");

    // 1. Clean up old NexGuard rules
    let _ = reset_rules();

    // 2. Apply new rules
    for (i, rule) in rules.iter().enumerate() {
        let direction = if rule.direction == "inbound" { "in" } else { "out" };
        let action = if rule.action == "allow" { "allow" } else { "block" };
        
        let mut cmd = Command::new("netsh");
        cmd.args([
            "advfirewall", "firewall", "add", "rule",
            &format!("name=NexGuardRule_{}", i),
            &format!("dir={}", direction),
            &format!("action={}", action),
            &format!("protocol={}", rule.protocol.to_uppercase()),
        ]);

        if let Some(port) = rule.port {
            cmd.args(["localport", &port.to_string()]);
        }
        
        if let Some(ip) = &rule.remote_ip {
            cmd.args(["remoteip", ip]);
        }

        let output = cmd.output().map_err(|e| e.to_string())?;
        
        if output.status.success() {
            info!("Applied Windows Firewall Rule {}", i);
        } else {
            error!("Failed to apply rule {}: {}", i, String::from_utf8_lossy(&output.stderr));
        }
    }

    Ok(())
}

pub fn reset_rules() -> Result<(), String> {
    info!("Resetting Windows Firewall NexGuard rules...");
    let _ = Command::new("netsh")
        .args(["advfirewall", "firewall", "delete", "rule", "name=all"])
        .output();
    Ok(())
}