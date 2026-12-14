use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ScanType {
    Quick,
    Full,
    Custom,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScanRequest {
    pub scan_type: ScanType,
    pub target_paths: Option<Vec<PathBuf>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScanResult {
    pub file_path: PathBuf,
    pub threat_name: String,
    pub severity: String,
    pub action_taken: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScanProgress {
    pub current_file: String,
    pub files_scanned: u64,
    pub threats_found: u64,
    pub percent_complete: f32,
}