mod config;
mod db;
mod middleware;
mod routes;
mod router;
mod services;
mod state;

use config::Config;
use state::AppState;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting NexGuard Server...");

    let config = Config::from_env();

    let db = db::pool::connect_db(&config.database_url).await;

    let state = AppState { db, config: config.clone() };

    tokio::spawn(async move {
        services::keep_alive::start_keep_alive().await;
    });

    let app = router::build_router(state);

    let addr = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    
    tracing::info!("Listening on {}", addr);
    
    axum::serve(listener, app).await.unwrap();
}