use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FirewallProfile {
    Home,
    Public,
    Custom,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FirewallRule {
    pub id: String,
    pub app_name: Option<String>,
    pub remote_ip: Option<String>,
    pub port: Option<u16>,
    pub protocol: String,
    pub action: String, // "allow" or "block"
    pub direction: String, // "inbound" or "outbound"
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConnectionLog {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub app_name: String,
    pub remote_ip: String,
    pub port: u16,
    pub action: String,
}