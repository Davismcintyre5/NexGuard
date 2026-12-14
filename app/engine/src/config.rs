use serde::{Deserialize, Serialize};
use std::env;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EngineConfig {
    pub api_url: String,
    pub socket_path: String,
    pub db_path: PathBuf,
    pub quarantine_dir: PathBuf,
    pub log_level: String,
}

impl Default for EngineConfig {
    fn default() -> Self {
        let base_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("NexGuard");
        
        // Ensure directory exists
        let _ = std::fs::create_dir_all(&base_dir);

        let socket_path = if cfg!(target_os = "windows") {
            r"\\.\pipe\nexguard-engine".to_string()
        } else {
            "/tmp/nexguard-engine.sock".to_string()
        };

        Self {
            api_url: env::var("NEXGUARD_API_URL").unwrap_or_else(|_| "https://nexguardapi.hdm.co.ke".into()),
            socket_path,
            db_path: base_dir.join("engine.db"),
            quarantine_dir: base_dir.join("quarantine"),
            log_level: env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        }
    }
}