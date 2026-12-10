mod trial_expiry;

use sqlx::postgres::PgPoolOptions;
use std::env;
use std::time::Duration;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    // 1. Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting NexGuard Background Jobs Worker...");

    // 2. Load env
    dotenvy::dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    // 3. Connect to DB
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to DB");

    tracing::info!("Connected to database. Starting job loop...");

    // 4. Run job loop (every 60 seconds)
    let mut interval = tokio::time::interval(Duration::from_secs(60));
    
    loop {
        interval.tick().await;
        
        // Run the trial expiry job
        if let Err(e) = trial_expiry::run(&pool).await {
            tracing::error!("Trial expiry job failed: {}", e);
        }
    }
}