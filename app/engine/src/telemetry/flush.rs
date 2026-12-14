use reqwest::Client;
use serde_json::json;
use tracing::{info, error};
use crate::telemetry::TelemetryEvent;

pub async fn send_events_to_cloud(api_url: &str, events: &[TelemetryEvent]) -> Result<(), String> {
    let client = Client::new();
    let url = format!("{}/api/telemetry/events", api_url);

    // In a real app, you must load the user's JWT or Device Token from the OS Keychain
    // to authenticate this request.
    let auth_token = "USER_JWT_TOKEN_HERE"; 

    let payload = json!({
        "events": events
    });

    let response = client.post(&url)
        .header("Authorization", format!("Bearer {}", auth_token))
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await;

    match response {
        Ok(res) if res.status().is_success() => {
            info!("Cloud accepted {} telemetry events.", events.len());
            Ok(())
        }
        Ok(res) => {
            let status = res.status();
            let text = res.text().await.unwrap_or_default();
            error!("Cloud rejected telemetry: {} - {}", status, text);
            Err(format!("HTTP {}", status))
        }
        Err(e) => {
            error!("Network error sending telemetry: {}", e);
            Err(e.to_string())
        }
    }
}