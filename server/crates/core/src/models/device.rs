use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct DeviceRegistration {
    pub device_fingerprint: String,
    pub os: String,
    pub app_version: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DeviceResponse {
    pub device_id: Uuid,
    pub registered_at: chrono::DateTime<chrono::Utc>,
}