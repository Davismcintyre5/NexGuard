pub mod quarantine;
pub mod delete;
pub mod repair;
pub mod restore;

use std::path::Path;
use tracing::{info, warn, error};
use crate::av::Threat;

/// Defines the available actions for a detected threat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RemediationAction {
    Quarantine,
    Delete,
    Repair,
    Ignore,
}

/// Orchestrates the remediation process based on the threat type and chosen action.
pub fn remediate(
    threat: &Threat, 
    action: RemediationAction, 
    quarantine_dir: &Path
) -> Result<String, String> {
    info!("Initiating remediation for {:?} with action {:?}", threat.file_path, action);

    match action {
        RemediationAction::Quarantine => {
            match quarantine::quarantine_file(&threat.file_path, quarantine_dir) {
                Ok(vault_path) => {
                    info!("Successfully quarantined to {:?}", vault_path);
                    Ok("Quarantined".to_string())
                }
                Err(e) => {
                    error!("Failed to quarantine: {}", e);
                    Err(e)
                }
            }
        }
        RemediationAction::Delete => {
            match delete::secure_delete(&threat.file_path) {
                Ok(_) => {
                    info!("Successfully securely deleted.");
                    Ok("Deleted".to_string())
                }
                Err(e) => {
                    error!("Failed to securely delete: {}", e);
                    Err(e)
                }
            }
        }
        RemediationAction::Repair => {
            match repair::repair_file(&threat.file_path) {
                Ok(_) => {
                    info!("Successfully repaired.");
                    Ok("Repaired".to_string())
                }
                Err(e) => {
                    warn!("Failed to repair: {}. Falling back to quarantine.", e);
                    // If repair fails, automatically quarantine as a safety net
                    match quarantine::quarantine_file(&threat.file_path, quarantine_dir) {
                        Ok(_) => Ok("Quarantined (Repair Failed)".to_string()),
                        Err(q_err) => Err(q_err),
                    }
                }
            }
        }
        RemediationAction::Ignore => {
            warn!("Threat ignored by user policy: {:?}", threat.file_path);
            Ok("Ignored".to_string())
        }
    }
}

/// A helper to restore a file if the user realizes it was a false positive.
pub fn restore_quarantined_file(
    quarantine_path: &Path, 
    original_path: &Path
) -> Result<(), String> {
    restore::restore_from_quarantine(quarantine_path, original_path)
}