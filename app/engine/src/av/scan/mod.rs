pub mod quick;
pub mod full;
pub mod custom;
pub mod realtime;
pub mod memory;
pub mod boot;
pub mod scheduled;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ScanType {
    Quick,
    Full,
    Custom,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScanRequest {
    pub scan_type: ScanType,
    pub target_paths: Option<Vec<PathBuf>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScanProgress {
    pub current_file: String,
    pub files_scanned: u64,
    pub threats_found: u64,
    pub percent_complete: f32,
}