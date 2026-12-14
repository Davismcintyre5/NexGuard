use crate::firewall::FirewallRule;

pub fn get_rules() -> Vec<FirewallRule> {
    // In a real app, you would fetch these from the local SQLite database
    // where the user's custom rules are stored.
    vec![
        FirewallRule {
            id: "custom_in_block".into(),
            app_name: None,
            remote_ip: None,
            port: None,
            protocol: "any".into(),
            action: "block".into(),
            direction: "inbound".into(),
        },
        FirewallRule {
            id: "custom_out_allow".into(),
            app_name: None,
            remote_ip: None,
            port: None,
            protocol: "any".into(),
            action: "allow".into(),
            direction: "outbound".into(),
        },
    ]
}