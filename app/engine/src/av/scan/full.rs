use std::path::PathBuf;
use tracing::info;
use crate::av::scan::ScanProgress;
use crate::av::engine::signature::SignatureEngine;
use walkdir::WalkDir;

pub async fn run(signature_engine: &SignatureEngine, mut on_progress: impl FnMut(ScanProgress)) -> u64 {
    info!("Starting Full System Scan...");
    let mut threats_found = 0;
    let mut files_scanned = 0;

    // On Windows, scan C:\. On Unix, scan /
    let root = if cfg!(target_os = "windows") { "C:\\" } else { "/" };

    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            files_scanned += 1;
            let path = entry.path().to_path_buf();

            if let Some(_threat) = signature_engine.scan_file(&path).await {
                threats_found += 1;
            }

            // Update progress every 100 files to avoid UI lag
            if files_scanned % 100 == 0 {
                on_progress(ScanProgress {
                    current_file: path.to_string_lossy().to_string(),
                    files_scanned,
                    threats_found,
                    percent_complete: 10.0, // Needs real calculation based on total size
                });
            }
        }
    }

    info!("Full Scan complete. Found {} threats.", threats_found);
    threats_found
}