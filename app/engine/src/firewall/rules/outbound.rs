use crate::firewall::FirewallRule;

pub fn get_outbound_rules(rules: &[FirewallRule]) -> Vec<FirewallRule> {
    rules.iter()
        .filter(|r| r.direction == "outbound")
        .cloned()
        .collect()
}

pub fn should_allow_outbound(rules: &[FirewallRule], ip: &str, port: u16) -> bool {
    let outbound_rules = get_outbound_rules(rules);
    
    // Default allow outbound if no rules match
    for rule in outbound_rules {
        let ip_match = rule.remote_ip.as_deref().map_or(true, |r_ip| r_ip == ip);
        let port_match = rule.port.map_or(true, |r_port| r_port == port);
        
        if ip_match && port_match {
            return rule.action == "allow";
        }
    }
    
    true
}