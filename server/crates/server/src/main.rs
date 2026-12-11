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
    // 1. Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting NexGuard Server...");

    // 2. Load Config
    let config = Config::from_env();

    // 3. Connect to DB
    let db = db::pool::connect_db(&config.database_url).await;

    // 4. Create AppState
    let state = AppState { db, config: config.clone() };

    // 5. Spawn Keep-Alive Task
    tokio::spawn(async move {
        services::keep_alive::start_keep_alive().await;
    });

    // 6. Build Router
    let app = router::build_router(state);

    // 7. Bind to PORT (Render sets this) or fallback to 5000
    let port = std::env::var("PORT").unwrap_or_else(|_| "5000".to_string());
    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    
    tracing::info!("Listening on {}", addr);
    
    // 8. Serve with graceful shutdown
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("Shutting down gracefully...");
}