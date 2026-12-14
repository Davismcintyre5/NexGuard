pub mod server;
pub mod handlers;
pub mod auth;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct IpcRequest {
    pub id: String,
    pub command: String,
    pub payload: Option<serde_json::Value>,
    pub token: Option<String>, // Per-install auth token
}

#[derive(Debug, Serialize, Deserialize)]
pub struct IpcResponse {
    pub id: String,
    pub status: String, // "success" or "error"
    pub data: Option<serde_json::Value>,
    pub error: Option<String>,
}

impl IpcResponse {
    pub fn success(id: String, data: serde_json::Value) -> Self {
        Self {
            id,
            status: "success".into(),
            data: Some(data),
            error: None,
        }
    }

    pub fn error(id: String, error: String) -> Self {
        Self {
            id,
            status: "error".into(),
            data: None,
            error: Some(error),
        }
    }
}