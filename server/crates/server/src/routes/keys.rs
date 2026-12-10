use axum::{extract::{State, Path}, http::StatusCode, response::IntoResponse, Json};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;
use rand::{distributions::Alphanumeric, Rng};
use sha2::{Digest, Sha256};

use crate::{state::AppState, db::queries::api_keys, middleware::auth_jwt::AuthUser};

#[derive(Deserialize)]
pub struct CreateKeyPayload {
    label: String,
}

pub async fn list_keys(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> impl IntoResponse {
    match api_keys::get_keys_for_user(&state.db, auth_user.user_id).await {
        Ok(keys) => {
            let response: Vec<_> = keys.into_iter().map(|k| json!({
                "id": k.id,
                "prefix": k.key_prefix,
                "label": k.label,
                "created_at": k.created_at
            })).collect();
            (StatusCode::OK, Json(json!(response)))
        },
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}

pub async fn create_key(
    State(state): State<AppState>,
    auth_user: AuthUser, 
    Json(payload): Json<CreateKeyPayload>,
) -> impl IntoResponse {
    let random_part: String = rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(32)
        .map(char::from)
        .collect();
    let raw_key = format!("ng_live_{}", random_part);
    let key_prefix = raw_key[..12].to_string();

    let mut hasher = Sha256::new();
    hasher.update(raw_key.as_bytes());
    let key_hash = format!("{:x}", hasher.finalize());

    match api_keys::create_api_key(&state.db, auth_user.user_id, &key_prefix, &key_hash, &payload.label).await {
        Ok(key_id) => (StatusCode::CREATED, Json(json!({
            "id": key_id,
            "key": raw_key,
            "label": payload.label,
            "message": "Save this key securely. You will not be able to see it again."
        }))),
        Err(e) => {
            tracing::error!("DB error creating API key: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"})))
        }
    }
}

pub async fn revoke_key(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(key_id): Path<Uuid>,
) -> impl IntoResponse {
    match api_keys::revoke_key(&state.db, auth_user.user_id, key_id).await {
        Ok(true) => (StatusCode::OK, Json(json!({"message": "API Key revoked"}))),
        Ok(false) => (StatusCode::NOT_FOUND, Json(json!({"error": "Key not found or already revoked"}))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"}))),
    }
}