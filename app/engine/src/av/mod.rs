pub mod scan;
pub mod engine;
pub mod remediation;
pub mod monitor;
pub mod rules;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Threat {
    pub file_path: PathBuf,
    pub threat_name: String,
    pub severity: String, // "low", "medium", "high", "critical"
    pub action_taken: String,
}