use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct FeedManifest {
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub signature: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SignatureFeed {
    pub version: u64,
    pub signatures: Vec<String>,
}