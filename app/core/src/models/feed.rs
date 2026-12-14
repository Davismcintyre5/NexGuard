use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]  // <-- Clone added
pub struct FeedManifest {
    pub version: u64,
    pub url: String,
    pub sha256: String,
    pub signature: String,
    pub published_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]  // <-- Clone added
pub struct SignatureFeed {
    pub version: u64,
    pub hashes: Vec<String>,
    pub firewall_rules: Vec<String>,
}