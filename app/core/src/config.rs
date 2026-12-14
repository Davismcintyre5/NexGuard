use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EngineConfig {
    pub api_url: String,
    pub socket_path: String,
    pub log_level: String,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            api_url: "https://nexguardapi.hdm.co.ke".into(),
            socket_path: if cfg!(target_os = "windows") {
                r"\\.\pipe\nexguard-engine".into()
            } else {
                "/tmp/nexguard-engine.sock".into()
            },
            log_level: "info".into(),
        }
    }
}