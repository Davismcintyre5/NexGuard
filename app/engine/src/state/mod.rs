pub mod store;
pub mod keychain;

use sqlx::SqlitePool;
use tracing::{info, error};
use crate::config::EngineConfig;
use crate::error::EngineError;

pub struct EngineState {
    pub config: EngineConfig,
    pub db: SqlitePool,
    pub ipc_token: Option<String>,
    
    // Feature toggles
    pub av_enabled: bool,
    pub firewall_enabled: bool,
    pub vpn_connected: bool,
}

impl EngineState {
    pub async fn new(config: &EngineConfig) -> Result<Self, EngineError> {
        info!("Initializing Engine State...");

        // 1. Initialize SQLite Database
        let db = store::init_db(&config.db_path).await?;

        // 2. Retrieve or generate IPC Auth Token
        let ipc_token = keychain::get_or_create_token().await?;

        // 3. Initialize directories
        if !config.quarantine_dir.exists() {
            std::fs::create_dir_all(&config.quarantine_dir)
                .map_err(|e| EngineError::Io(e))?;
        }

        info!("Engine State initialized successfully.");

        Ok(Self {
            config: config.clone(),
            db,
            ipc_token: Some(ipc_token),
            av_enabled: true,
            firewall_enabled: true,
            vpn_connected: false,
        })
    }

    /// Helper to update the local signature database when a new feed arrives
    pub async fn update_signature_db(&mut self, hashes: Vec<String>, _rules: Vec<String>) -> Result<(), String> {
        info!("Updating signature DB with {} new hashes...", hashes.len());
        store::save_signatures(&self.db, hashes).await.map_err(|e| e.to_string())
    }
}