use reqwest::Client;
use tracing::{info, error};
use crate::feed::FeedManifest;
use crate::verifier;

pub async fn fetch_and_verify_manifest(api_url: &str) -> Result<Option<FeedManifest>, String> {
    info!("Fetching latest feed manifest from {}", api_url);
    
    let client = Client::new();
    // In a real production environment, this should be an authenticated request or public endpoint
    let url = format!("{}/api/feed/manifest", api_url);
    
    let response = match client.get(&url).send().await {
        Ok(res) => res,
        Err(e) => return Err(format!("Failed to connect to feed server: {}", e)),
    };

    if !response.status().is_success() {
        return Err(format!("Feed server returned status: {}", response.status()));
    }

    let manifest: FeedManifest = match response.json().await {
        Ok(m) => m,
        Err(e) => return Err(format!("Failed to parse manifest JSON: {}", e)),
    };

    // Verify the Ed25519 signature of the manifest
    // This ensures the manifest was signed by the NexGuard Cloud Private Key
    if !verifier::verify_feed_manifest(&manifest) {
        error!("SECURITY ALERT: Feed manifest signature is INVALID! Potential MITM attack.");
        return Err("Invalid manifest signature".into());
    }

    info!("Feed manifest version {} verified successfully.", manifest.version);
    Ok(Some(manifest))
}