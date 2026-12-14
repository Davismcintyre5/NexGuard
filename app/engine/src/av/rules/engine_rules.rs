use std::path::{Path, PathBuf};
use tracing::info;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EngineRules {
    /// Paths (files or folders) that are explicitly ignored by the scanner.
    pub exclusions: Vec<PathBuf>,
    /// Max file size to scan (default 100MB) to prevent freezing on huge ISOs.
    pub max_file_size_bytes: u64,
}

impl Default for EngineRules {
    fn default() -> Self {
        Self {
            exclusions: Vec::new(),
            max_file_size_bytes: 100 * 1024 * 1024, // 100 MB
        }
    }
}

impl EngineRules {
    /// Adds a new path to the exclusions list.
    pub fn add_exclusion(&mut self, path: PathBuf) {
        if !self.exclusions.contains(&path) {
            info!("Adding AV exclusion: {:?}", path);
            self.exclusions.push(path);
        }
    }

    /// Removes a path from the exclusions list.
    pub fn remove_exclusion(&mut self, path: &Path) {
        self.exclusions.retain(|p| p != path);
        info!("Removed AV exclusion: {:?}", path);
    }

    /// Checks if a file should be skipped based on exclusions or size limits.
    pub fn should_skip(&self, path: &Path, file_size: u64) -> bool {
        // 1. Check size limit
        if file_size > self.max_file_size_bytes {
            return true;
        }

        // 2. Check exclusions
        for exclusion in &self.exclusions {
            if path.starts_with(exclusion) {
                return true;
            }
        }

        false
    }
}