use sqlx::postgres::{PgPool, PgPoolOptions};
use std::time::Duration;
use tracing::info;

pub async fn connect_db(database_url: &str) -> PgPool {
    info!("Connecting to PostgreSQL...");
    
    let pool = PgPoolOptions::new()
        .max_connections(20)
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    // Run a simple query to verify connection
    if let Err(e) = sqlx::query("SELECT 1").execute(&pool).await {
        panic!("Failed to verify database connection: {}", e);
    }

    info!("Successfully connected to PostgreSQL");
    pool
}