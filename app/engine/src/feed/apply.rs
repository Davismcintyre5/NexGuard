use reqwest::Client;
use tracing::{info, error};
use sha2::{Sha256, Digest};
use nexguard_core::crypto::hashing::sha256_hex;
use crate::feed::{FeedManifest, SignatureFeed};
use crate::state::EngineState;

pub async fn apply_feed_update(manifest: &FeedManifest, state: &mut EngineState) -> Result<(), String> {
    info!("Downloading signature feed version {}...", manifest.version);

    // 1. Download the binary feed
    let client = Client::new();
    let response = match client.get(&manifest.url).send().await {
        Ok(res) => res,
        Err(e) => return Err(format!("Failed to download feed: {}", e)),
    };

    let bytes = match response.bytes().await {
        Ok(b) => b,
        Err(e) => return Err(format!("Failed to read feed bytes: {}", e)),
    };

    // 2. Verify the SHA-256 hash matches the manifest
    let downloaded_hash = sha256_hex(&bytes);
    if downloaded_hash != manifest.sha256 {
        error!("SECURITY ALERT: Feed hash mismatch! Expected {}, got {}", manifest.sha256, downloaded_hash);
        return Err("Feed hash mismatch (corrupted download or tampered file)".into());
    }
    info!("Feed hash verified successfully.");

    // 3. Parse the feed
    let feed: SignatureFeed = match serde_json::from_slice(&bytes) {
        Ok(f) => f,
        Err(e) => return Err(format!("Failed to parse signature feed: {}", e)),
    };

    // 4. Save to the local SQLite database
    // (In a real app, you would insert these hashes into a table and hot-reload the SignatureEngine)
    info!("Applying {} signatures and {} firewall rules...", feed.hashes.len(), feed.firewall_rules.len());
    
    // Update the local state engine
    state.update_signature_db(feed.hashes, feed.firewall_rules).await?;

    info!("Feed applied successfully. Engine is up to date.");
    Ok(())
}