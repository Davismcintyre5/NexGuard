use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Serialize, sqlx::FromRow)]
pub struct SecurityEvent {
    pub id: Uuid,
    pub ip_address: Option<String>,
    pub threat_type: Option<String>,
    pub payload: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

pub async fn log_threat(
    pool: &PgPool,
    user_id: Uuid,
    ip_address: &str,
    threat_type: &str,
    payload: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        INSERT INTO security_events (user_id, ip_address, threat_type, payload)
        VALUES ($1, $2, $3, $4)
        "#,
        user_id, ip_address, threat_type, payload
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_events_for_user(pool: &PgPool, user_id: Uuid, limit: i64) -> Result<Vec<SecurityEvent>, sqlx::Error> {
    sqlx::query_as!(
        SecurityEvent,
        r#"
        SELECT id, ip_address, threat_type, payload, created_at
        FROM security_events
        WHERE user_id = $1
        ORDER BY created_at DESC
        LIMIT $2
        "#,
        user_id, limit
    )
    .fetch_all(pool)
    .await
}

pub async fn get_all_events(pool: &PgPool, limit: i64) -> Result<Vec<SecurityEvent>, sqlx::Error> {
    sqlx::query_as!(
        SecurityEvent,
        r#"
        SELECT id, ip_address, threat_type, payload, created_at
        FROM security_events
        ORDER BY created_at DESC
        LIMIT $1
        "#,
        limit as i64
    )
    .fetch_all(pool)
    .await
}