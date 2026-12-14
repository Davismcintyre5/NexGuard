use std::path::PathBuf;
use tracing::info;
use crate::av::scan::ScanProgress;
use crate::av::engine::signature::SignatureEngine;

pub async fn run(signature_engine: &SignatureEngine, mut on_progress: impl FnMut(ScanProgress)) -> u64 {
    info!("Starting Quick Scan...");
    let mut threats_found = 0;
    
    let target_dirs = get_quick_scan_paths();
    let total_files = 0; // In a real implementation, count files first for accurate percentage
    let mut files_scanned = 0;

    for dir in target_dirs {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    files_scanned += 1;
                    
                    // Check file against signature engine
                    if let Some(threat) = signature_engine.scan_file(&path).await {
                        threats_found += 1;
                        // Handle threat (quarantine) - done in remediation module
                    }

                    on_progress(ScanProgress {
                        current_file: path.to_string_lossy().to_string(),
                        files_scanned,
                        threats_found,
                        percent_complete: 50.0, // Mock progress
                    });
                }
            }
        }
    }
    
    info!("Quick Scan complete. Found {} threats.", threats_found);
    threats_found
}

fn get_quick_scan_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(download_dir) = dirs::download_dir() {
        paths.push(download_dir);
    }
    if let Some(temp_dir) = std::env::temp_dir().to_str() {
        paths.push(PathBuf::from(temp_dir));
    }
    paths
}