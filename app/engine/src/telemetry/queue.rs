use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{sleep, Duration};
use tracing::{info, error};
use crate::state::EngineState;
use crate::telemetry::flush::send_events_to_cloud;

pub async fn run(state: Arc<RwLock<EngineState>>) {
    info!("Starting Telemetry Queue Worker (Interval: 5 minutes)...");

    loop {
        // Wait 5 minutes before the next batch
        sleep(Duration::from_secs(300)).await;

        let (events, api_url) = {
            let st = state.read().await;
            // In a real app, fetch these from the SQLite `telemetry_queue` table
            let mock_events = vec![]; 
            (mock_events, st.config.api_url.clone())
        };

        if !events.is_empty() {
            info!("Found {} pending telemetry events. Flushing to cloud...", events.len());
            
            match send_events_to_cloud(&api_url, &events).await {
                Ok(_) => {
                    info!("Telemetry batch sent successfully.");
                    // Here you would execute: DELETE FROM telemetry_queue WHERE id IN (...)
                }
                Err(e) => {
                    error!("Failed to send telemetry batch: {}. Will retry in 5 mins.", e);
                    // Events stay in the DB and will be retried on the next loop
                }
            }
        }
    }
}