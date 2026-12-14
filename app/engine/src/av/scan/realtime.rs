use notify::{Watcher, RecursiveMode, Event, EventKind};
use std::sync::mpsc::channel;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error};
use crate::state::EngineState;
use crate::av::engine::signature::SignatureEngine;

pub fn start_watcher(state: Arc<RwLock<EngineState>>) {
    info!("Starting Real-time Protection watcher...");
    
    let (tx, rx) = channel();
    let mut watcher = notify::recommended_watcher(tx).expect("Failed to create watcher");
    
    // Watch common folders
    if let Some(download_dir) = dirs::download_dir() {
        let _ = watcher.watch(&download_dir, RecursiveMode::Recursive);
    }
    if let Some(temp_dir) = std::env::temp_dir().to_str() {
        let _ = watcher.watch(&std::path::PathBuf::from(temp_dir), RecursiveMode::Recursive);
    }

    std::thread::spawn(move || {
        for res in rx {
            match res {
                Ok(event) => {
                    if let EventKind::Create(_) | EventKind::Modify(_) = event.kind {
                        for path in event.paths {
                            if path.is_file() {
                                let state_clone = state.clone();
                                tokio::spawn(async move {
                                    let engine = SignatureEngine::new();
                                    if let Some(threat) = engine.scan_file(&path).await {
                                        error!("REAL-TIME THREAT DETECTED: {:?}", threat);
                                        let mut st = state_clone.write().await;
                                        let _ = crate::av::remediation::quarantine::quarantine_file(
                                            &threat.file_path, 
                                            &st.config.quarantine_dir
                                        );
                                    }
                                });
                            }
                        }
                    }
                },
                Err(e) => error!("Watcher error: {:?}", e),
            }
        }
    });
}