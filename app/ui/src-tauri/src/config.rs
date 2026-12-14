use std::env;

/// Configuration for the Tauri UI shell.
/// This handles locating the local Engine socket and setting up the IPC token.
pub struct TauriConfig {
    pub engine_socket_path: String,
    pub ipc_token: String,
    pub api_url: String,
}

impl TauriConfig {
    /// Loads the configuration, falling back to sensible defaults for the OS.
    pub fn load() -> Self {
        let engine_socket_path = if cfg!(target_os = "windows") {
            r"\\.\pipe\nexguard-engine".to_string()
        } else {
            "/tmp/nexguard-engine.sock".to_string()
        };

        // In production, this token should be loaded from the OS Keychain.
        // For development, it falls back to a default token.
        let ipc_token = env::var("NEXGUARD_IPC_TOKEN")
            .unwrap_or_else(|_| "dev-token-12345".to_string());

        let api_url = env::var("NEXGUARD_API_URL")
            .unwrap_or_else(|_| "https://nexguardapi.hdm.co.ke".to_string());

        Self {
            engine_socket_path,
            ipc_token,
            api_url,
        }
    }

    /// Returns the socket path for the current OS.
    pub fn socket_path() -> String {
        if cfg!(target_os = "windows") {
            r"\\.\pipe\nexguard-engine".to_string()
        } else {
            "/tmp/nexguard-engine.sock".to_string()
        }
    }
}