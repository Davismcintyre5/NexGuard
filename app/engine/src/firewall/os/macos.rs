use std::process::Command;
use tracing::{info, error};
use crate::firewall::FirewallRule;

const PF_CONF_PATH: &str = "/tmp/nexguard_pf.conf";
const ANCHOR_NAME: &str = "com.nexguard";

pub fn apply_rules(rules: &[FirewallRule]) -> Result<(), String> {
    info!("Applying macOS Firewall rules via pfctl...");

    let mut pf_conf = String::new();
    pf_conf.push_str(&format!("anchor \"{}\"\n", ANCHOR_NAME));
    pf_conf.push_str(&format!("load anchor \"{}\" from \"{}\"\n", ANCHOR_NAME, PF_CONF_PATH));

    let mut rule_conf = String::new();
    for rule in rules {
        let action = if rule.action == "allow" { "pass" } else { "block" };
        let direction = if rule.direction == "inbound" { "in" } else { "out" };
        
        let mut line = format!("{} {} proto {} ", action, direction, rule.protocol);
        
        if let Some(ip) = &rule.remote_ip {
            line.push_str(&format!("from {} ", ip));
        } else {
            line.push_str("from any ");
        }

        if let Some(port) = rule.port {
            line.push_str(&format!("to any port {}\n", port));
        } else {
            line.push_str("to any\n");
        }
        
        rule_conf.push_str(&line);
    }

    std::fs::write(PF_CONF_PATH, rule_conf).map_err(|e| e.to_string())?;
    std::fs::write("/tmp/nexguard_main.conf", pf_conf).map_err(|e| e.to_string())?;

    let output = Command::new("pfctl")
        .args(["-f", "/tmp/nexguard_main.conf"])
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        info!("macOS pf rules applied successfully.");
    } else {
        error!("Failed to apply pf rules: {}", String::from_utf8_lossy(&output.stderr));
    }

    Ok(())
}

pub fn reset_rules() -> Result<(), String> {
    info!("Resetting macOS Firewall NexGuard anchor...");
    let _ = Command::new("pfctl").args(["-a", ANCHOR_NAME, "-F", "all"]).output();
    let _ = std::fs::remove_file(PF_CONF_PATH);
    let _ = std::fs::remove_file("/tmp/nexguard_main.conf");
    Ok(())
}