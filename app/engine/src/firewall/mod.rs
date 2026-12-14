pub mod rules;
pub mod engine;
pub mod os;
pub mod profiles;
pub mod log;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FirewallProfile {
    Home,
    Public,
    Custom,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FirewallRule {
    pub id: String,
    pub app_name: Option<String>,
    pub remote_ip: Option<String>,
    pub port: Option<u16>,
    pub protocol: String, // "tcp", "udp", "any"
    pub action: String,   // "allow", "block"
    pub direction: String, // "inbound", "outbound"
}