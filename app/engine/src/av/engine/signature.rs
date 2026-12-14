use std::path::Path;
use tracing::{info, warn};
use nexguard_core::crypto::hashing::sha256_hex;
use crate::av::Threat;

pub struct SignatureEngine {
    // In production, this is loaded from the signed feed
    bad_hashes: Vec<String>,
}

impl SignatureEngine {
    pub fn new() -> Self {
        Self {
            bad_hashes: vec![
                // Example hash for EICAR test file
                "275a021bbfb6489e54d471899f7db9d1663fc695ec2fe2a2c4538aabf651fd0f".to_string(),
            ],
        }
    }

    pub async fn scan_file(&self, path: &Path) -> Option<Threat> {
        // 1. Read file
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => return None,
        };

        // 2. Hash it
        let hash = sha256_hex(&data);

        // 3. Check against signature database
        if self.bad_hashes.contains(&hash) {
            warn!("Threat detected: {:?} matches signature {}", path, hash);
            return Some(Threat {
                file_path: path.to_path_buf(),
                threat_name: "EICAR-Test-Signature".to_string(),
                severity: "high".to_string(),
                action_taken: "pending".to_string(),
            });
        }

        // 4. Run Heuristics (if hash is clean)
        if crate::av::engine::heuristic::is_suspicious(&data, path) {
            return Some(Threat {
                file_path: path.to_path_buf(),
                threat_name: "Suspicious.Heuristic".to_string(),
                severity: "medium".to_string(),
                action_taken: "pending".to_string(),
            });
        }

        None
    }
}