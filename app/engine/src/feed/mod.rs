pub mod manifest;
pub mod apply;
pub mod ack;

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize)]
pub struct FeedManifest {
    pub version: u64,
    pub url: String,
    pub sha256: String,
    pub signature: String,
    pub published_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SignatureFeed {
    pub version: u64,
    pub hashes: Vec<String>,
    pub firewall_rules: Vec<String>,
}