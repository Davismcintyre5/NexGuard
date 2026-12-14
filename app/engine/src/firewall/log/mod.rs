pub mod db;

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConnectionLog {
    pub id: String,
    pub app_name: String,
    pub remote_ip: String,
    pub port: u16,
    pub protocol: String,
    pub action: String, // "allow" or "block"
    pub timestamp: DateTime<Utc>,
}