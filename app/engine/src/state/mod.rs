pub mod store;
pub mod keychain;

use sqlx::SqlitePool;
use tracing::info;
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::config::EngineConfig;
use crate::error::EngineError;

#[derive(Clone, Debug, Default)]
pub struct ScanState {
    pub scanning: bool,
    pub current_file: String,
    pub files_scanned: u64,
    pub threats_found: u64,
    pub percent_complete: f32,
    pub finished: bool,
    pub last_threats: u64,
}

pub struct EngineState {
    pub config: EngineConfig,
    pub db: SqlitePool,
    pub ipc_token: Option<String>,
    
    pub av_enabled: bool,
    pub firewall_enabled: bool,
    pub firewall_profile: String,
    pub vpn_connected: bool,
    
    pub scan_state: Arc<RwLock<ScanState>>,
}

impl EngineState {
    pub async fn new(config: &EngineConfig) -> Result<Self, EngineError> {
        info!("Initializing Engine State...");

        let db = store::init_db(&config.db_path).await
            .map_err(EngineError::Database)?;

        let ipc_token = keychain::get_or_create_token().await
            .map_err(EngineError::Crypto)?;

        if !config.quarantine_dir.exists() {
            std::fs::create_dir_all(&config.quarantine_dir)
                .map_err(EngineError::Io)?;
        }

        info!("Engine State initialized successfully.");

        Ok(Self {
            config: config.clone(),
            db,
            ipc_token: Some(ipc_token),
            av_enabled: true,
            firewall_enabled: false,
            firewall_profile: "home".into(),
            vpn_connected: false,
            scan_state: Arc::new(RwLock::new(ScanState::default())),
        })
    }

    pub async fn update_signature_db(&mut self, hashes: Vec<String>, _rules: Vec<String>) -> Result<(), String> {
        info!("Updating signature DB with {} new hashes...", hashes.len());
        store::save_signatures(&self.db, hashes).await.map_err(|e| e.to_string())
    }
}