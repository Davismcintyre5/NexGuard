use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct VpnServer {
    pub id: String,
    pub name: String,
    pub country: String,
    pub latency_ms: u32,
    pub public_key: String,
    pub endpoint: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VpnStatus {
    pub connected: bool,
    pub server: Option<VpnServer>,
    pub ip_address: Option<String>,
    pub bytes_in: u64,
    pub bytes_out: u64,
}