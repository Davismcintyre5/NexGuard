use serde::{Deserialize, Serialize};
use crate::firewall::FirewallRule;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RuleSet {
    pub rules: Vec<FirewallRule>,
    pub active_profile: String, // "home", "public", "custom"
}

impl RuleSet {
    pub fn new(profile: &str, rules: Vec<FirewallRule>) -> Self {
        Self {
            rules,
            active_profile: profile.to_string(),
        }
    }

    pub fn add_rule(&mut self, rule: FirewallRule) {
        // Remove existing rule with the same ID if it exists
        self.rules.retain(|r| r.id != rule.id);
        self.rules.push(rule);
    }

    pub fn remove_rule(&mut self, id: &str) {
        self.rules.retain(|r| r.id != id);
    }

    pub fn get_rule(&self, id: &str) -> Option<&FirewallRule> {
        self.rules.iter().find(|r| r.id == id)
    }
}