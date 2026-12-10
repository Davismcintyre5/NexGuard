use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use regex::Regex;

use crate::{
    state::AppState,
    middleware::auth_apikey::ApiKeyAuth,
    db::queries::telemetry,
};

#[derive(Deserialize)]
pub struct InspectRequest {
    pub ip_address: String,
    pub http_method: String,
    pub path: String,
    pub payload: String,
    pub user_agent: String,
}

#[derive(Serialize)]
pub struct InspectResponse {
    pub action: String,
    pub reason: Option<String>,
    pub threat_type: Option<String>,
}

pub async fn inspect_traffic(
    State(state): State<AppState>,
    api_auth: ApiKeyAuth,
    Json(req): Json<InspectRequest>,
) -> impl IntoResponse {
    // 1. Check IP Blacklist
    if req.ip_address.starts_with("192.168.1.100") || req.ip_address == "10.0.0.5" {
        let _ = telemetry::log_threat(&state.db, api_auth.user_id, &req.ip_address, "Blocklisted IP", &req.payload).await;
        return (StatusCode::OK, Json(InspectResponse {
            action: "block".into(),
            reason: Some("IP flagged in threat intelligence".into()),
            threat_type: Some("Blocklisted IP".into()),
        }));
    }

    // 2. SQL Injection Detection
    let sqli_patterns = vec![
        "(?i)(\\bOR\\b|\\bAND\\b)\\s+['\"]?\\d+['\"]?\\s*=\\s*['\"]?\\d+", 
        "(?i)UNION\\s+(ALL\\s+)?SELECT", 
        "(?i)(DROP|TRUNCATE|DELETE)\\s+TABLE", 
    ];
    
    for pattern in sqli_patterns {
        if Regex::new(pattern).unwrap().is_match(&req.payload) {
            let _ = telemetry::log_threat(&state.db, api_auth.user_id, &req.ip_address, "SQL Injection", &req.payload).await;
            return (StatusCode::OK, Json(InspectResponse {
                action: "block".into(),
                reason: Some("Malicious SQL pattern detected".into()),
                threat_type: Some("SQL Injection".into()),
            }));
        }
    }

    // 3. Cross-Site Scripting (XSS) Detection
    let xss_patterns = vec![
        "(?i)<script.*?>.*?</script.*?>",
        "(?i)javascript:",
        "(?i)<img\\s+src.*?onerror",
    ];
    
    for pattern in xss_patterns {
        if Regex::new(pattern).unwrap().is_match(&req.payload) {
            let _ = telemetry::log_threat(&state.db, api_auth.user_id, &req.ip_address, "XSS", &req.payload).await;
            return (StatusCode::OK, Json(InspectResponse {
                action: "block".into(),
                reason: Some("Malicious script pattern detected".into()),
                threat_type: Some("XSS".into()),
            }));
        }
    }

    // 4. Path Traversal Detection
    if req.path.contains("../") || req.path.contains("..\\") {
        let _ = telemetry::log_threat(&state.db, api_auth.user_id, &req.ip_address, "Path Traversal", &req.payload).await;
        return (StatusCode::OK, Json(InspectResponse {
            action: "block".into(),
            reason: Some("Directory traversal attempt".into()),
            threat_type: Some("Path Traversal".into()),
        }));
    }

    // 5. Allow clean traffic
    (StatusCode::OK, Json(InspectResponse {
        action: "allow".into(),
        reason: None,
        threat_type: None,
    }))
}