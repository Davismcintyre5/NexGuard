use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::{info, error};
use std::time::Instant;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ServerInfo {
    pub id: String,
    pub name: String,
    pub country: String,
    pub endpoint: String,
    pub public_key: String,
    pub latency_ms: Option<u32>,
}

pub async fn fetch_servers_from_cloud(api_url: &str) -> Result<Vec<ServerInfo>, String> {
    info!("Fetching VPN server list from cloud...");

    let client = Client::new();
    let url = format!("{}/api/vpn/servers", api_url);

    let response = match client.get(&url).send().await {
        Ok(res) if res.status().is_success() => res,
        Ok(res) => return Err(format!("Server returned status: {}", res.status())),
        Err(e) => return Err(format!("Network error: {}", e)),
    };

    let mut servers: Vec<ServerInfo> = match response.json().await {
        Ok(s) => s,
        Err(e) => return Err(format!("Failed to parse server list: {}", e)),
    };

    // Benchmark latency for each server
    for server in &mut servers {
        server.latency_ms = Some(ping_server(&server.endpoint).await);
    }

    // Sort by latency (fastest first)
    servers.sort_by(|a, b| a.latency_ms.cmp(&b.latency_ms));

    info!("Loaded {} VPN servers.", servers.len());
    Ok(servers)
}

async fn ping_server(endpoint: &str) -> u32 {
    let start = Instant::now();
    let client = Client::new();
    
    // Simple HEAD request to test latency
    let _ = client.head(format!("https://{}", endpoint)).timeout(std::time::Duration::from_secs(2)).send().await;
    
    start.elapsed().as_millis() as u32
}