use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// ------------------------------------------------------------------
/// UI -> Engine Commands (The payloads sent inside IpcRequest)
/// ------------------------------------------------------------------

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum EngineCommand {
    /// Simple health check
    Ping,
    
    /// Request current status of all modules
    GetStatus,
    
    /// Start a scan
    StartScan {
        scan_type: String, // "quick", "full", "custom"
        paths: Option<Vec<PathBuf>>,
    },
    
    /// Cancel an ongoing scan
    CancelScan,
    
    /// Quarantine actions
    GetQuarantineList,
    RestoreFromQuarantine { quarantine_id: String },
    DeleteFromQuarantine { quarantine_id: String },
    
    /// Firewall actions
    SetFirewallProfile { profile: String }, // "home", "public", "custom"
    GetActiveConnections,
    
    /// VPN actions
    VpnConnect { server_id: String },
    VpnDisconnect,
    VpnGetStatus,
    
    /// Update engine settings
    UpdateSettings {
        realtime_protection: Option<bool>,
        auto_quarantine: Option<bool>,
        theme: Option<String>,
    },
}

/// ------------------------------------------------------------------
/// Engine -> UI Events (Streamed asynchronously to the UI)
/// ------------------------------------------------------------------

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "event", content = "payload")]
pub enum EngineEvent {
    /// Emitted periodically during a scan
    ScanProgress {
        current_file: String,
        files_scanned: u64,
        threats_found: u64,
        percent_complete: f32,
    },
    
    /// Emitted when a threat is found and remediated
    ThreatDetected {
        file_path: String,
        threat_name: String,
        severity: String,
        action_taken: String,
    },
    
    /// Emitted when a scan finishes
    ScanComplete {
        total_files: u64,
        threats_found: u64,
        duration_secs: u64,
    },
    
    /// Emitted when VPN connection state changes
    VpnStatusChanged {
        connected: bool,
        server_ip: Option<String>,
    },
    
    /// Emitted when a firewall rule is triggered
    FirewallAlert {
        app_name: String,
        remote_ip: String,
        action: String,
    },
}

/// ------------------------------------------------------------------
/// Helper structs for specific payloads
/// ------------------------------------------------------------------

#[derive(Debug, Serialize, Deserialize)]
pub struct ScanConfig {
    pub scan_type: String,
    pub paths: Vec<PathBuf>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuarantineItem {
    pub id: String,
    pub original_path: String,
    pub threat_name: String,
    pub quarantined_at: String,
    pub file_size: u64,
}