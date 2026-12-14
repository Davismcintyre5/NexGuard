pub mod queue;
pub mod flush;

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TelemetryEvent {
    pub event_type: String,     // e.g., "threat_blocked", "firewall_block"
    pub severity: String,       // e.g., "high", "medium"
    pub timestamp: DateTime<Utc>,
    pub details: serde_json::Value,
}