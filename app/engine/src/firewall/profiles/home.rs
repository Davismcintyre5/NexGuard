use crate::firewall::FirewallRule;

pub fn get_rules() -> Vec<FirewallRule> {
    vec![
        // 1. Block all inbound traffic by default
        FirewallRule {
            id: "home_in_block".into(),
            app_name: None,
            remote_ip: None,
            port: None,
            protocol: "any".into(),
            action: "block".into(),
            direction: "inbound".into(),
        },
        // 2. Allow outbound traffic
        FirewallRule {
            id: "home_out_allow".into(),
            app_name: None,
            remote_ip: None,
            port: None,
            protocol: "any".into(),
            action: "allow".into(),
            direction: "outbound".into(),
        },
        // 3. Allow local network inbound (e.g., for printers, file sharing)
        FirewallRule {
            id: "home_local_allow".into(),
            app_name: None,
            remote_ip: Some("192.168.0.0/16".into()), // Common local subnet
            port: None,
            protocol: "any".into(),
            action: "allow".into(),
            direction: "inbound".into(),
        },
    ]
}