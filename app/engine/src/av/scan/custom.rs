use std::path::PathBuf;
use tracing::info;
use crate::av::scan::ScanProgress;
use crate::av::engine::signature::SignatureEngine;

pub async fn run(paths: Vec<PathBuf>, signature_engine: &SignatureEngine, mut on_progress: impl FnMut(ScanProgress)) -> u64 {
    info!("Starting Custom Scan...");
    let mut threats_found = 0;
    let mut files_scanned = 0;

    for path in paths {
        if path.is_file() {
            files_scanned += 1;
            if let Some(_threat) = signature_engine.scan_file(&path).await {
                threats_found += 1;
            }
        } else if path.is_dir() {
            for entry in walkdir::WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
                if entry.file_type().is_file() {
                    files_scanned += 1;
                    if let Some(_threat) = signature_engine.scan_file(entry.path()).await {
                        threats_found += 1;
                    }
                }
            }
        }
    }

    on_progress(ScanProgress {
        current_file: "Complete".into(),
        files_scanned,
        threats_found,
        percent_complete: 100.0,
    });

    threats_found
}