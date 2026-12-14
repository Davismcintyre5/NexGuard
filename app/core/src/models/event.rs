use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SecurityEvent {
    pub event_type: String,
    pub severity: Severity,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub details: serde_json::Value,
}