pub mod tunnel;
pub mod crypto;
pub mod protocol;
pub mod client;
pub mod servers;
pub mod log;

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// Represents a VPN server that the client can connect to.
/// Fetched from the cloud via `servers::registry`.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VpnServer {
    pub id: String,
    pub name: String,
    pub country: String,
    pub endpoint: String,
    pub public_key: String,
    pub latency_ms: Option<u32>,
}

/// Represents the current state of the VPN connection.
/// Sent to the UI whenever the status changes.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VpnStatus {
    pub connected: bool,
    pub server: Option<VpnServer>,
    pub ip_address: Option<String>,
    pub bytes_in: u64,
    pub bytes_out: u64,
    pub connected_at: Option<DateTime<Utc>>,
}

impl Default for VpnStatus {
    fn default() -> Self {
        Self {
            connected: false,
            server: None,
            ip_address: None,
            bytes_in: 0,
            bytes_out: 0,
            connected_at: None,
        }
    }
}

impl VpnStatus {
    /// Creates a new status object when the VPN connects.
    pub fn new_connected(server: VpnServer, assigned_ip: String) -> Self {
        Self {
            connected: true,
            server: Some(server),
            ip_address: Some(assigned_ip),
            bytes_in: 0,
            bytes_out: 0,
            connected_at: Some(Utc::now()),
        }
    }

    /// Updates the data transfer statistics.
    pub fn update_traffic(&mut self, bytes_in: u64, bytes_out: u64) {
        self.bytes_in += bytes_in;
        self.bytes_out += bytes_out;
    }

    /// Resets the status when the VPN disconnects.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}