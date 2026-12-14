use reqwest::Client;
use serde_json::json;
use tracing::{info, warn};

pub async fn lookup_cloud_reputation(api_url: &str, hash: &str) -> bool {
    info!("Looking up hash reputation in cloud: {}", hash);
    
    let client = Client::new();
    
    // We call our own backend (the /v1/inspect endpoint)
    let payload = json!({
        "ip_address": "127.0.0.1",
        "http_method": "GET",
        "path": "/file-hash",
        "payload": hash,
        "user_agent": "NexGuard-Engine/1.0"
    });

    // Note: In a real app, you need an API key here to authenticate with the cloud.
    // We will load this from the OS Keychain later.
    let api_key = "dummy_key"; 

    match client.post(format!("{}/v1/inspect", api_url))
        .header("x-api-key", api_key)
        .json(&payload)
        .send()
        .await 
    {
        Ok(res) if res.status().is_success() => {
            if let Ok(json) = res.json::<serde_json::Value>().await {
                if json["action"].as_str() == Some("block") {
                    warn!("Cloud flagged hash as malicious: {}", hash);
                    return true; // Malicious
                }
            }
        }
        _ => return false,
    }

    false
}