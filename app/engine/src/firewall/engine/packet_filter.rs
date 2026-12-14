use tracing::{warn, info};
use crate::firewall::FirewallRule;
use crate::firewall::rules::{inbound, outbound};

/// Evaluates a network packet against the active ruleset.
/// Returns `true` if allowed, `false` if blocked.
pub fn evaluate_packet(
    rules: &[FirewallRule],
    direction: &str, // "inbound" or "outbound"
    ip: &str,
    port: u16,
) -> bool {
    let allowed = if direction == "inbound" {
        inbound::should_allow_inbound(rules, ip, port)
    } else {
        outbound::should_allow_outbound(rules, ip, port)
    };

    if !allowed {
        warn!("FIREWALL BLOCK: {} packet to {}:{}", direction, ip, port);
    }

    allowed
}

/// Block an IP immediately (used by the UI "Block IP" button).
pub fn create_block_rule(ip: &str) -> FirewallRule {
    info!("Creating emergency block rule for IP: {}", ip);
    FirewallRule {
        id: format!("block_{}", ip.replace('.', "_")),
        app_name: None,
        remote_ip: Some(ip.to_string()),
        port: None,
        protocol: "any".into(),
        action: "block".into(),
        direction: "inbound".into(),
    }
}