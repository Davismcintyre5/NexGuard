use crate::firewall::FirewallRule;

pub fn get_app_rules(rules: &[FirewallRule], app_name: &str) -> Vec<FirewallRule> {
    rules.iter()
        .filter(|r| r.app_name.as_deref() == Some(app_name))
        .cloned()
        .collect()
}

pub fn is_app_blocked(rules: &[FirewallRule], app_name: &str) -> bool {
    let app_rules = get_app_rules(rules, app_name);
    
    for rule in app_rules {
        if rule.action == "block" {
            return true;
        }
    }
    
    false
}