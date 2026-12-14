use crate::firewall::FirewallRule;

pub fn get_inbound_rules(rules: &[FirewallRule]) -> Vec<FirewallRule> {
    rules.iter()
        .filter(|r| r.direction == "inbound")
        .cloned()
        .collect()
}

pub fn should_allow_inbound(rules: &[FirewallRule], ip: &str, port: u16) -> bool {
    let inbound_rules = get_inbound_rules(rules);
    
    for rule in inbound_rules {
        let ip_match = rule.remote_ip.as_deref().map_or(true, |r_ip| r_ip == ip);
        let port_match = rule.port.map_or(true, |r_port| r_port == port);
        
        if ip_match && port_match {
            return rule.action == "allow";
        }
    }
    
    false // Default deny inbound
}