use sqlx::postgres::{PgPool, PgPoolOptions, PgConnectOptions};
use std::str::FromStr;
use std::time::Duration;
use tracing::info;

pub async fn connect_db(database_url: &str) -> PgPool {
    info!("Connecting to PostgreSQL...");
    
    // Explicitly disable statement caching for Neon/PgBouncer
    let options = PgConnectOptions::from_str(database_url)
        .expect("Invalid DATABASE_URL format")
        .statement_cache_capacity(0); // <-- THE CRITICAL LINE

    let pool = PgPoolOptions::new()
        .max_connections(20)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(options) // <-- must use connect_with, not connect
        .await
        .expect("Failed to connect to PostgreSQL");

    // Verify connection
    if let Err(e) = sqlx::query("SELECT 1").execute(&pool).await {
        panic!("Failed to verify database connection: {}", e);
    }

    info!("Successfully connected to PostgreSQL");
    pool
}