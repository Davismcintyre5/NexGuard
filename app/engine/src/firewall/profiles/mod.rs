pub mod home;
pub mod public;
pub mod custom;

use crate::firewall::FirewallRule;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ProfileType {
    Home,
    Public,
    Custom,
}

impl ProfileType {
    /// Returns the pre-defined rules for the selected profile.
    pub fn get_rules(&self) -> Vec<FirewallRule> {
        match self {
            ProfileType::Home => home::get_rules(),
            ProfileType::Public => public::get_rules(),
            ProfileType::Custom => custom::get_rules(),
        }
    }
}