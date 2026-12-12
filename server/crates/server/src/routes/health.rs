use axum::{http::StatusCode, response::IntoResponse, Json};
use serde_json::json;

pub async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({ "status": "ok", "service": "nexguard-server" })))
}

// NEW: Root endpoint returning service info
pub async fn root_info() -> impl IntoResponse {
    (StatusCode::OK, Json(json!({
        "service": "NexGuard API",
        "version": env!("CARGO_PKG_VERSION"),
        "status": "online",
        "documentation": "https://nexguardapi.hdm.co.ke/api/support",
        "endpoints": {
            "health": "/health",
            "support": "/api/support",
            "auth": "/api/auth/login",
            "admin": "/admin/stats",
            "waf": "/v1/inspect"
        },
        "timestamp": chrono::Utc::now().to_rfc3339()
    })))
}