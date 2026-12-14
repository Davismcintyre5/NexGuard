use sqlx::SqlitePool;
use tracing::{info, error};
use uuid::Uuid;
use chrono::Utc;
use crate::firewall::log::ConnectionLog;

/// Records a blocked or allowed connection in the local database.
pub async fn record_connection(
    pool: &SqlitePool,
    app_name: &str,
    remote_ip: &str,
    port: u16,
    protocol: &str,
    action: &str,
) -> Result<(), String> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    // 1. Insert into connection_logs table
    let result = sqlx::query(
        r#"
        INSERT INTO connection_logs (id, app_name, remote_ip, port, protocol, action, timestamp)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#
    )
    .bind(&id)
    .bind(app_name)
    .bind(remote_ip)
    .bind(port as i64)
    .bind(protocol)
    .bind(action)
    .bind(&now)
    .execute(pool)
    .await;

    match result {
        Ok(_) => {
            info!("Logged {} connection: {} -> {}:{}", action, app_name, remote_ip, port);
            
            // 2. If it was blocked, also queue a telemetry event
            if action == "block" {
                let payload = serde_json::json!({
                    "app_name": app_name,
                    "remote_ip": remote_ip,
                    "port": port,
                    "protocol": protocol
                }).to_string();

                let _ = crate::state::store::queue_telemetry_event(
                    pool,
                    "firewall_block",
                    "medium",
                    &payload,
                ).await;
            }
            Ok(())
        }
        Err(e) => {
            error!("Failed to log connection: {}", e);
            Err(e.to_string())
        }
    }
}

/// Retrieves the 100 most recent connection logs for the UI.
pub async fn get_recent_logs(pool: &SqlitePool) -> Result<Vec<serde_json::Value>, String> {
    let rows = sqlx::query!(
        r#"
        SELECT id, app_name, remote_ip, port, protocol, action, timestamp
        FROM connection_logs
        ORDER BY timestamp DESC
        LIMIT 100
        "#
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    let logs = rows.into_iter().map(|r| serde_json::json!({
        "id": r.id,
        "app_name": r.app_name,
        "remote_ip": r.remote_ip,
        "port": r.port,
        "protocol": r.protocol,
        "action": r.action,
        "timestamp": r.timestamp
    })).collect();

    Ok(logs)
}

/// Clears old logs (e.g., older than 30 days) to keep the DB small.
pub async fn prune_old_logs(pool: &SqlitePool) -> Result<(), String> {
    let _ = sqlx::query(
        r#"
        DELETE FROM connection_logs 
        WHERE timestamp < datetime('now', '-30 days')
        "#
    )
    .execute(pool)
    .await;

    info!("Pruned connection logs older than 30 days.");
    Ok(())
}