use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};
use std::path::Path;
use tracing::info;
use uuid::Uuid;
use chrono::Utc;

pub async fn init_db(db_path: &Path) -> Result<SqlitePool, sqlx::Error> {
    info!("Connecting to SQLite at {:?}", db_path);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&format!("sqlite:{}?mode=rwc", db_path.to_string_lossy()))
        .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS quarantine (
            id TEXT PRIMARY KEY,
            original_path TEXT NOT NULL,
            vault_path TEXT NOT NULL,
            threat_name TEXT NOT NULL,
            quarantined_at TEXT NOT NULL
        );
        "#
    ).execute(&pool).await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS scan_history (
            id TEXT PRIMARY KEY,
            scan_type TEXT NOT NULL,
            files_scanned INTEGER NOT NULL,
            threats_found INTEGER NOT NULL,
            duration_secs INTEGER NOT NULL,
            created_at TEXT NOT NULL
        );
        "#
    ).execute(&pool).await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS signatures (
            hash TEXT PRIMARY KEY
        );
        "#
    ).execute(&pool).await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS telemetry_queue (
            id TEXT PRIMARY KEY,
            event_type TEXT NOT NULL,
            severity TEXT NOT NULL,
            payload TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        "#
    ).execute(&pool).await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS connection_logs (
            id TEXT PRIMARY KEY,
            app_name TEXT NOT NULL,
            remote_ip TEXT NOT NULL,
            port INTEGER NOT NULL,
            protocol TEXT NOT NULL,
            action TEXT NOT NULL,
            timestamp TEXT NOT NULL
        );
        "#
    ).execute(&pool).await?;

    info!("SQLite database initialized successfully.");
    Ok(pool)
}

pub async fn save_quarantine_item(
    pool: &SqlitePool,
    original_path: &str,
    vault_path: &str,
    threat_name: &str,
) -> Result<(), sqlx::Error> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        r#"INSERT INTO quarantine (id, original_path, vault_path, threat_name, quarantined_at) 
           VALUES (?, ?, ?, ?, ?)"#
    )
    .bind(&id)
    .bind(original_path)
    .bind(vault_path)
    .bind(threat_name)
    .bind(&now)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_quarantine_items(pool: &SqlitePool) -> Result<Vec<serde_json::Value>, sqlx::Error> {
    let rows: Vec<(String, String, String, String)> = sqlx::query_as(
        r#"SELECT id, original_path, threat_name, quarantined_at FROM quarantine ORDER BY quarantined_at DESC"#
    )
    .fetch_all(pool)
    .await?;

    let items = rows.into_iter().map(|(id, original_path, threat_name, quarantined_at)| serde_json::json!({
        "id": id,
        "original_path": original_path,
        "threat_name": threat_name,
        "quarantined_at": quarantined_at
    })).collect();

    Ok(items)
}

pub async fn save_signatures(pool: &SqlitePool, hashes: Vec<String>) -> Result<(), sqlx::Error> {
    for hash in hashes {
        let _ = sqlx::query("INSERT OR IGNORE INTO signatures (hash) VALUES (?)")
            .bind(hash)
            .execute(pool)
            .await;
    }
    Ok(())
}

pub async fn queue_telemetry_event(
    pool: &SqlitePool,
    event_type: &str,
    severity: &str,
    payload: &str,
) -> Result<(), sqlx::Error> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        r#"INSERT INTO telemetry_queue (id, event_type, severity, payload, created_at) 
           VALUES (?, ?, ?, ?, ?)"#
    )
    .bind(&id)
    .bind(event_type)
    .bind(severity)
    .bind(payload)
    .bind(&now)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_pending_telemetry(pool: &SqlitePool) -> Result<Vec<serde_json::Value>, sqlx::Error> {
    let rows: Vec<(String, String, String, String, String)> = sqlx::query_as(
        r#"SELECT id, event_type, severity, payload, created_at FROM telemetry_queue ORDER BY created_at ASC LIMIT 50"#
    )
    .fetch_all(pool)
    .await?;

    let events = rows.into_iter().map(|(id, event_type, severity, payload, created_at)| serde_json::json!({
        "id": id,
        "event_type": event_type,
        "severity": severity,
        "details": payload,
        "timestamp": created_at
    })).collect();

    Ok(events)
}

pub async fn clear_telemetry_events(pool: &SqlitePool, ids: Vec<String>) -> Result<(), sqlx::Error> {
    for id in ids {
        let _ = sqlx::query("DELETE FROM telemetry_queue WHERE id = ?")
            .bind(id)
            .execute(pool)
            .await;
    }
    Ok(())
}