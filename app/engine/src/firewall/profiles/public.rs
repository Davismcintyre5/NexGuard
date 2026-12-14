use crate::firewall::FirewallRule;

pub fn get_rules() -> Vec<FirewallRule> {
    vec![
        // 1. Block ALL inbound traffic
        FirewallRule {
            id: "pub_in_block".into(),
            app_name: None,
            remote_ip: None,
            port: None,
            protocol: "any".into(),
            action: "block".into(),
            direction: "inbound".into(),
        },
        // 2. Allow Outbound DNS (Port 53)
        FirewallRule {
            id: "pub_out_dns".into(),
            app_name: None,
            remote_ip: None,
            port: Some(53),
            protocol: "udp".into(),
            action: "allow".into(),
            direction: "outbound".into(),
        },
        // 3. Allow Outbound HTTPS (Port 443)
        FirewallRule {
            id: "pub_out_https".into(),
            app_name: None,
            remote_ip: None,
            port: Some(443),
            protocol: "tcp".into(),
            action: "allow".into(),
            direction: "outbound".into(),
        },
        // 4. Allow Outbound HTTP (Port 80)
        FirewallRule {
            id: "pub_out_http".into(),
            app_name: None,
            remote_ip: None,
            port: Some(80),
            protocol: "tcp".into(),
            action: "allow".into(),
            direction: "outbound".into(),
        },
        // 5. Block all other outbound traffic
        FirewallRule {
            id: "pub_out_block".into(),
            app_name: None,
            remote_ip: None,
            port: None,
            protocol: "any".into(),
            action: "block".into(),
            direction: "outbound".into(),
        },
    ]
}