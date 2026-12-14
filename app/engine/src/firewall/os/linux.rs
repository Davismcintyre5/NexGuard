use std::process::Command;
use tracing::{info, error};
use crate::firewall::FirewallRule;

const CHAIN_NAME: &str = "NEXGUARD";

pub fn apply_rules(rules: &[FirewallRule]) -> Result<(), String> {
    info!("Applying Linux Firewall rules via iptables...");

    // 1. Reset existing chain
    let _ = reset_rules();

    // 2. Create a dedicated chain for NexGuard
    let _ = Command::new("iptables").args(["-N", CHAIN_NAME]).output();
    
    // 3. Link the chain to INPUT and OUTPUT
    let _ = Command::new("iptables").args(["-I", "INPUT", "-j", CHAIN_NAME]).output();
    let _ = Command::new("iptables").args(["-I", "OUTPUT", "-j", CHAIN_NAME]).output();

    // 4. Apply rules to our custom chain
    for rule in rules {
        let action = if rule.action == "allow" { "ACCEPT" } else { "DROP" };
        let direction = if rule.direction == "inbound" { "INPUT" } else { "OUTPUT" };

        let mut cmd = Command::new("iptables");
        cmd.args(["-A", CHAIN_NAME]);

        if let Some(port) = rule.port {
            cmd.args(["-p", &rule.protocol, "--dport", &port.to_string()]);
        }
        
        if let Some(ip) = &rule.remote_ip {
            cmd.args(["-s", ip]);
        }

        cmd.args(["-j", action]);

        let output = cmd.output().map_err(|e| e.to_string())?;
        
        if output.status.success() {
            info!("Applied iptables rule to {}", direction);
        } else {
            error!("Failed to apply iptables rule: {}", String::from_utf8_lossy(&output.stderr));
        }
    }

    Ok(())
}

pub fn reset_rules() -> Result<(), String> {
    info!("Resetting Linux Firewall NexGuard chain...");
    let _ = Command::new("iptables").args(["-D", "INPUT", "-j", CHAIN_NAME]).output();
    let _ = Command::new("iptables").args(["-D", "OUTPUT", "-j", CHAIN_NAME]).output();
    let _ = Command::new("iptables").args(["-F", CHAIN_NAME]).output();
    let _ = Command::new("iptables").args(["-X", CHAIN_NAME]).output();
    Ok(())
}