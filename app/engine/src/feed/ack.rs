use reqwest::Client;
use serde_json::json;
use tracing::{info, warn};

pub async fn send_ack(api_url: &str, version: u64, status: &str) {
    info!("Sending feed rollout acknowledgement for version {}...", version);

    let client = Client::new();
    let url = format!("{}/api/feed/ack", api_url);
    
    // In a real app, you would include the device_id in this payload
    // and authenticate with the device's token.
    let payload = json!({
        "version": version,
        "status": status,
        "applied_at": chrono::Utc::now().to_rfc3339()
    });

    let response = client.post(&url)
        .json(&payload)
        .send()
        .await;

    match response {
        Ok(res) if res.status().is_success() => {
            info!("Feed ack sent successfully.");
        }
        Ok(res) => {
            warn!("Feed ack failed with status: {}", res.status());
        }
        Err(e) => {
            warn!("Failed to send feed ack: {}", e);
        }
    }
}