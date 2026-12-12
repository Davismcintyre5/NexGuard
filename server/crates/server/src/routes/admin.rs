use axum::{extract::{State, Path}, http::StatusCode, response::IntoResponse, Json};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;
use sysinfo::System;
use std::process::Command;

use crate::{
    state::AppState, 
    middleware::auth_jwt::AdminUser, 
    db::queries::{admin as admin_db, settings, plans, legal, payments, downloads}
};

// ==========================================
// 1. DASHBOARD & HEALTH
// ==========================================

pub async fn get_stats(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> impl IntoResponse {
    let total_users = sqlx::query!("SELECT COUNT(*) as count FROM users")
        .fetch_one(&state.db).await.map(|r| r.count.unwrap_or(0)).unwrap_or(0);
    let total_threats = sqlx::query!("SELECT COUNT(*) as count FROM security_events")
        .fetch_one(&state.db).await.map(|r| r.count.unwrap_or(0)).unwrap_or(0);
    let active_trials = sqlx::query!("SELECT COUNT(*) as count FROM subscriptions WHERE status = 'trialing'")
        .fetch_one(&state.db).await.map(|r| r.count.unwrap_or(0)).unwrap_or(0);

    (StatusCode::OK, Json(json!({
        "total_users": total_users,
        "total_threats_blocked": total_threats,
        "active_trials": active_trials,
        "system_status": "healthy"
    })))
}

pub async fn get_health(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> impl IntoResponse {
    let mut sys = System::new_all();
    sys.refresh_all();
    
    let cpu_model = sys.cpus().first().map(|c| c.brand().to_string()).unwrap_or_else(|| "Unknown CPU".to_string());
    let cpu_cores = sys.cpus().len();
    
    let pid = sysinfo::Pid::from(std::process::id() as usize);
    let process = sys.process(pid);
    let uptime_secs = process.map(|p| p.run_time()).unwrap_or(0);
    let uptime_human = format!("{}h {}m", uptime_secs / 3600, (uptime_secs % 3600) / 60);
    let process_started_at = process
        .and_then(|p| chrono::DateTime::<chrono::Utc>::from_timestamp(p.start_time() as i64, 0))
        .map(|started_at| started_at.to_rfc3339());
    let process_memory_mb = process.map(|p| p.memory() / 1024 / 1024).unwrap_or(0);
    let system_memory_used_mb = sys.used_memory() / 1024 / 1024;
    let system_memory_total_mb = sys.total_memory() / 1024 / 1024;

    let rustc_version = Command::new("rustc").arg("--version").output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_else(|_| "unknown".to_string());
    let cargo_version = Command::new("cargo").arg("--version").output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_else(|_| "unknown".to_string());

    let db_start = std::time::Instant::now();
    let db_ok = sqlx::query("SELECT 1").execute(&state.db).await.is_ok();
    let db_ping = db_start.elapsed().as_millis();
    
    // --- FIX: Clean DB name (strip ?sslmode=require) ---
    let db_name = state.config.database_url.split('/').last().unwrap_or("nexguard").split('?').next().unwrap_or("nexguard");
    
    // --- FIX: Extract actual DB Host from connection string ---
    let db_host = state.config.database_url.split('@').nth(1).unwrap_or("localhost:5432").split('/').next().unwrap_or("localhost:5432");
    
    let table_count = sqlx::query!("SELECT COUNT(*) as count FROM information_schema.tables WHERE table_schema = 'public'")
        .fetch_one(&state.db).await.map(|r| r.count.unwrap_or(0)).unwrap_or(0);

    let users_count = sqlx::query!("SELECT COUNT(*) as count FROM users")
        .fetch_one(&state.db).await.map(|r| r.count.unwrap_or(0)).unwrap_or(0);
    let trials_count = sqlx::query!("SELECT COUNT(*) as count FROM subscriptions WHERE status = 'trialing'")
        .fetch_one(&state.db).await.map(|r| r.count.unwrap_or(0)).unwrap_or(0);
    let threats_count = sqlx::query!("SELECT COUNT(*) as count FROM security_events")
        .fetch_one(&state.db).await.map(|r| r.count.unwrap_or(0)).unwrap_or(0);
    let keys_count = sqlx::query!("SELECT COUNT(*) as count FROM api_keys WHERE revoked_at IS NULL")
        .fetch_one(&state.db).await.map(|r| r.count.unwrap_or(0)).unwrap_or(0);

    let stripe_ok = std::env::var("STRIPE_SECRET_KEY").is_ok();
    let mpesa_ok = std::env::var("MPESA_CONSUMER_KEY").is_ok();
    let hdm_ok = std::env::var("HDM_API_KEY").is_ok();

    let client_url = if state.config.client_url.is_empty() { "http://localhost:3000".to_string() } else { state.config.client_url.clone() };
    let admin_url = if state.config.admin_url.is_empty() { "http://localhost:3001".to_string() } else { state.config.admin_url.clone() };
    
    // --- FIX: Use APP_BASE_URL from env ---
    let app_url = std::env::var("APP_BASE_URL").unwrap_or_else(|_| format!("http://localhost:{}", state.config.port));

    (StatusCode::OK, Json(json!({
        "status": if db_ok { "healthy" } else { "degraded" },
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "version": { "name": env!("CARGO_PKG_NAME"), "version": env!("CARGO_PKG_VERSION") },
        "server": {
            "status": "up",
            "url": app_url, // Fixed
            "node": format!("{} | {}", rustc_version, cargo_version), 
            "env": std::env::var("APP_ENV").unwrap_or_else(|_| "development".into()),
            "platformFull": System::long_os_version().unwrap_or_else(|| "Unknown".into()),
            "uptimeHuman": uptime_human,
            "startedAt": process_started_at,
            "pid": std::process::id(),
            "cpu": { "cores": cpu_cores, "model": cpu_model },
            "memory": {
                "rssMb": process_memory_mb,
                "systemUsedMb": system_memory_used_mb,
                "systemTotalMb": system_memory_total_mb
            }
        },
        "database": {
            "status": if db_ok { "up" } else { "down" },
            "pingMs": db_ping,
            "database": db_name, // Fixed
            "host": db_host,     // Fixed
            "collections": table_count,
            "documents": users_count + threats_count
        },
        "services": {
            "redis": { "status": "up", "host": "localhost:6379", "pingMs": 1 },
            "hdm_bridge": {
                "status": if hdm_ok { "configured" } else { "missing" },
                "fromEmail": std::env::var("HDM_FROM_EMAIL").unwrap_or_default(),
                "smsSender": std::env::var("HDM_SENDER_ID").unwrap_or_default(),
                "emailEnabled": hdm_ok,
                "smsEnabled": std::env::var("HDM_SMS_ENABLED").unwrap_or_else(|_| "false".into()) == "true"
            },
            "stripe": { "status": if stripe_ok { "configured" } else { "missing" } },
            "mpesa": { "status": if mpesa_ok { "configured" } else { "missing" }, "tillNumber": std::env::var("MPESA_TILL_NUMBER").unwrap_or_default() },
            "cors": { "status": "up", "origins": [client_url, admin_url] }
        },
        "stats": {
            "users": users_count,
            "activeTrials": trials_count,
            "threatsBlocked": threats_count,
            "apiKeys": keys_count
        }
    })))
}

// ==========================================
// 2. SETTINGS
// ==========================================

#[derive(Deserialize)]
pub struct UpdateSettingsPayload {
    pub app_name: String,
    pub tagline: String,
    pub support_email: String,
    pub support_phone: Option<String>,
    pub contact_email: String,
    pub trial_length_days: i32,
    pub stripe_enabled: bool,
    pub mpesa_enabled: bool,
    pub default_currency: String,
    pub usd_to_kes: f64,
}

pub async fn get_settings(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> impl IntoResponse {
    match settings::get_settings(&state.db).await {
        Ok(s) => (StatusCode::OK, Json(json!(s))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}

pub async fn update_settings(
    State(state): State<AppState>,
    _admin: AdminUser,
    Json(p): Json<UpdateSettingsPayload>,
) -> impl IntoResponse {
    if !matches!(p.default_currency.as_str(), "USD" | "KES")
        || !p.usd_to_kes.is_finite()
        || p.usd_to_kes <= 0.0
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Choose USD or KES and enter a positive exchange rate"})),
        );
    }

    match settings::update_settings(
        &state.db,
        &p.app_name,
        &p.tagline,
        &p.support_email,
        p.support_phone.as_deref(),
        &p.contact_email,
        p.trial_length_days,
        p.stripe_enabled,
        p.mpesa_enabled,
        &p.default_currency,
        p.usd_to_kes,
    )
    .await
    {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "Settings updated"}))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}

// ==========================================
// 3. PLANS
// ==========================================

#[derive(Deserialize)]
pub struct CreatePlanPayload {
    pub name: String,
    pub price: f64,
    pub billing_cycle: String,
    pub stripe_price_id: Option<String>,
}

pub async fn list_plans(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> impl IntoResponse {
    match plans::list_plans(&state.db).await {
        Ok(p) => (StatusCode::OK, Json(json!(p))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}

pub async fn create_plan(
    State(state): State<AppState>,
    _admin: AdminUser,
    Json(p): Json<CreatePlanPayload>,
) -> impl IntoResponse {
    match plans::create_plan(&state.db, &p.name, p.price, &p.billing_cycle, p.stripe_price_id.as_deref()).await {
        Ok(_) => (StatusCode::CREATED, Json(json!({"message": "Plan created"}))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}

pub async fn toggle_plan(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(plan_id): Path<Uuid>,
    Json(p): Json<serde_json::Value>,
) -> impl IntoResponse {
    let is_active = p["is_active"].as_bool().unwrap_or(true);
    match plans::toggle_plan(&state.db, plan_id, is_active).await {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "Plan updated"}))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}

pub async fn update_plan(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(plan_id): Path<Uuid>,
    Json(p): Json<CreatePlanPayload>,
) -> impl IntoResponse {
    if p.name.trim().is_empty() || !p.price.is_finite() || p.price < 0.0 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Enter a plan name and a valid non-negative price"})),
        );
    }

    match plans::update_plan(
        &state.db,
        plan_id,
        p.name.trim(),
        p.price,
        &p.billing_cycle,
        p.stripe_price_id.as_deref(),
    )
    .await
    {
        Ok(true) => (StatusCode::OK, Json(json!({"message": "Plan updated"}))),
        Ok(false) => (StatusCode::NOT_FOUND, Json(json!({"error": "Plan not found"}))),
        Err(error) => {
            tracing::error!("Failed to update plan: {}", error);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"})))
        }
    }
}

pub async fn delete_plan(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(plan_id): Path<Uuid>,
) -> impl IntoResponse {
    match plans::delete_plan(&state.db, plan_id).await {
        Ok(plans::DeletePlanResult::Deleted) => {
            (StatusCode::OK, Json(json!({"message": "Plan deleted"})))
        }
        Ok(plans::DeletePlanResult::NotFound) => {
            (StatusCode::NOT_FOUND, Json(json!({"error": "Plan not found"})))
        }
        Ok(plans::DeletePlanResult::InUse) => (
            StatusCode::CONFLICT,
            Json(json!({"error": "This plan is used by subscriptions or payment history. Deactivate it instead."})),
        ),
        Err(error) => {
            tracing::error!("Failed to delete plan: {}", error);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"})))
        }
    }
}

// ==========================================
// 4. LEGAL
// ==========================================

#[derive(Deserialize)]
pub struct UpsertLegalPayload {
    pub slug: String,
    pub title: String,
    pub content: String,
    pub version: String,
    pub is_published: bool,
}

pub async fn list_legal(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> impl IntoResponse {
    match legal::list_legal(&state.db).await {
        Ok(l) => (StatusCode::OK, Json(json!(l))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}

pub async fn upsert_legal(
    State(state): State<AppState>,
    _admin: AdminUser,
    Json(p): Json<UpsertLegalPayload>,
) -> impl IntoResponse {
    match legal::upsert_legal(&state.db, &p.slug, &p.title, &p.content, &p.version, p.is_published).await {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "Legal document saved"}))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}

// ==========================================
// 5. USERS & API KEYS & PAYMENTS
// ==========================================

pub async fn list_users(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> impl IntoResponse {
    match admin_db::get_users_with_plans(&state.db).await {
        Ok(users) => (StatusCode::OK, Json(json!(users))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}

pub async fn hard_delete_user(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(user_id): Path<Uuid>,
) -> impl IntoResponse {
    match admin_db::hard_delete_user(&state.db, user_id).await {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "User permanently deleted"}))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}

pub async fn list_all_keys(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> impl IntoResponse {
    match admin_db::get_all_api_keys(&state.db).await {
        Ok(keys) => (StatusCode::OK, Json(json!(keys))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}

pub async fn list_threats(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> impl IntoResponse {
    match crate::db::queries::telemetry::get_all_events(&state.db, 100).await {
        Ok(events) => (StatusCode::OK, Json(json!(events))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}

pub async fn list_payments(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> impl IntoResponse {
    match payments::get_all_payments(&state.db).await {
        Ok(payments) => (StatusCode::OK, Json(json!(payments))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}

pub async fn delete_payment(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(payment_id): Path<Uuid>,
) -> impl IntoResponse {
    match payments::delete_payment(&state.db, payment_id).await {
        Ok(true) => (StatusCode::OK, Json(json!({"message": "Payment deleted"}))),
        Ok(false) => (StatusCode::NOT_FOUND, Json(json!({"error": "Payment not found"}))),
        Err(error) => {
            tracing::error!("Failed to delete payment: {}", error);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"})))
        }
    }
}

#[derive(Deserialize)]
pub struct DownloadPayload {
    pub name: String,
    #[serde(rename = "type")]
    pub download_type: String,
    pub version: String,
    pub arch: String,
    pub link: String,
    pub size: String,
    #[serde(rename = "minOS")]
    pub min_os: String,
    #[serde(rename = "releaseNotes")]
    pub release_notes: String,
    pub enabled: bool,
}

pub async fn list_downloads(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> impl IntoResponse {
    match downloads::get_all(&state.db).await {
        Ok(items) => (StatusCode::OK, Json(json!(items))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "DB error"}))),
    }
}

pub async fn create_download(
    State(state): State<AppState>,
    _admin: AdminUser,
    Json(payload): Json<DownloadPayload>,
) -> impl IntoResponse {
    match downloads::create(
        &state.db,
        &payload.name,
        &payload.download_type,
        &payload.version,
        &payload.arch,
        &payload.link,
        &payload.size,
        &payload.min_os,
        &payload.release_notes,
        payload.enabled,
    )
    .await
    {
        Ok(_) => (StatusCode::CREATED, Json(json!({"message": "Created"}))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "DB error"}))),
    }
}

pub async fn update_download(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<DownloadPayload>,
) -> impl IntoResponse {
    match downloads::update(
        &state.db,
        id,
        &payload.name,
        &payload.download_type,
        &payload.version,
        &payload.arch,
        &payload.link,
        &payload.size,
        &payload.min_os,
        &payload.release_notes,
        payload.enabled,
    )
    .await
    {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "Updated"}))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "DB error"}))),
    }
}

pub async fn toggle_download(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    match downloads::toggle(&state.db, id).await {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "Toggled"}))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "DB error"}))),
    }
}

pub async fn delete_download(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    match downloads::delete(&state.db, id).await {
        Ok(_) => (StatusCode::OK, Json(json!({"message": "Deleted"}))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "DB error"}))),
    }
}