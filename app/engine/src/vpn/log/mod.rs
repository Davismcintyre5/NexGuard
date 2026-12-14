use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use tracing::info;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VpnLog {
    pub server_id: String,
    pub connected_at: DateTime<Utc>,
    pub disconnected_at: Option<DateTime<Utc>>,
    pub bytes_in: u64,
    pub bytes_out: u64,
}

/// Records the start of a VPN session.
pub fn log_connect(server_id: &str) -> VpnLog {
    info!("VPN Connected to {}", server_id);
    VpnLog {
        server_id: server_id.to_string(),
        connected_at: Utc::now(),
        disconnected_at: None,
        bytes_in: 0,
        bytes_out: 0,
    }
}

/// Records the end of a VPN session and returns the final stats.
pub fn log_disconnect(mut log: VpnLog) -> VpnLog {
    log.disconnected_at = Some(Utc::now());
    let duration = log.disconnected_at.unwrap().signed_duration_since(log.connected_at);
    
    info!(
        "VPN Disconnected from {}. Session lasted {} seconds. Data used: {} bytes in, {} bytes out.",
        log.server_id, duration.num_seconds(), log.bytes_in, log.bytes_out
    );

    log
}