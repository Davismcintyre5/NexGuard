use reqwest::Client;
use std::env;
use std::time::Duration;
use tokio::time::{sleep, interval};
use tracing::{info, error, debug};

pub async fn start_keep_alive() {
    let enabled = env::var("KEEP_ALIVE_ENABLED").unwrap_or_else(|_| "false".into()) == "true";
    let verbose = env::var("KEEP_ALIVE_VERBOSE").unwrap_or_else(|_| "false".into()) == "true";
    let base_url = env::var("APP_BASE_URL").unwrap_or_else(|_| "http://localhost:5000".into());

    if !enabled {
        info!("Keep-Alive is disabled.");
        return;
    }

    let health_url = format!("{}/health", base_url.trim_end_matches('/'));
    info!("Keep-Alive enabled. Target: {}", health_url);

    let client = Client::new();

    // Let the server finish booting before the first ping.
    sleep(Duration::from_secs(60)).await;

    // Ping every 10 minutes.
    let mut ticker = interval(Duration::from_secs(600));
    loop {
        ticker.tick().await;

        if verbose {
            debug!("Pinging Keep-Alive: {}", health_url);
        }

        match client.get(&health_url).send().await {
            Ok(res) if res.status().is_success() => {
                if verbose {
                    info!("Keep-Alive ping successful: {}", res.status());
                }
            }
            Ok(res) => {
                error!("Keep-Alive ping failed with status: {}", res.status());
            }
            Err(e) => {
                error!("Keep-Alive ping connection error: {}", e);
            }
        }
    }
}