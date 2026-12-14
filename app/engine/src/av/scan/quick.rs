use std::path::PathBuf;
use tracing::info;
use crate::av::scan::ScanProgress;
use crate::av::engine::signature::SignatureEngine;

pub async fn run(signature_engine: &SignatureEngine, mut on_progress: impl FnMut(ScanProgress)) -> u64 {
    info!("Starting Quick Scan...");
    let mut threats_found = 0;
    let mut files_scanned = 0;
    let max_size = 50 * 1024 * 1024; // 50 MB

    let target_dirs = get_quick_scan_paths();
    let total_dirs = target_dirs.len();

    for (idx, dir) in target_dirs.iter().enumerate() {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    // Skip huge files
                    if let Ok(meta) = path.metadata() {
                        if meta.len() > max_size { continue; }
                    }
                    files_scanned += 1;
                    if let Some(_threat) = signature_engine.scan_file(&path).await {
                        threats_found += 1;
                    }
                    if files_scanned % 10 == 0 {
                        let pct = ((idx as f32 / total_dirs as f32) * 100.0).min(99.0);
                        on_progress(ScanProgress {
                            current_file: path.to_string_lossy().to_string(),
                            files_scanned,
                            threats_found,
                            percent_complete: pct,
                        });
                        info!("Scanned {} files so far...", files_scanned);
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

    info!("Quick Scan complete. Scanned {} files. Found {} threats.", files_scanned, threats_found);
    threats_found
}

fn get_quick_scan_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(d) = dirs::download_dir() { paths.push(d); }
    if let Some(t) = std::env::temp_dir().to_str() { paths.push(PathBuf::from(t)); }
    paths
}