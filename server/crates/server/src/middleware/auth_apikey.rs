use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::state::AppState;

// Extractor for the external /v1/ endpoints (requires valid API Key)
pub struct ApiKeyAuth {
    pub user_id: Uuid,
    pub key_id: Uuid,
}

#[async_trait]
impl FromRequestParts<AppState> for ApiKeyAuth {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let api_key = parts
            .headers
            .get("x-api-key")
            .and_then(|value| value.to_str().ok())
            .ok_or((StatusCode::UNAUTHORIZED, "Missing API key"))?;

        let mut hasher = Sha256::new();
        hasher.update(api_key.as_bytes());
        let key_hash = format!("{:x}", hasher.finalize());

        let record = sqlx::query!(
            r#"
            SELECT id, user_id 
            FROM api_keys 
            WHERE key_hash = $1 AND revoked_at IS NULL
            "#,
            key_hash
        )
        .fetch_optional(&state.db)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Database error"))?;

        match record {
            Some(row) => Ok(ApiKeyAuth {
                user_id: row.user_id,
                key_id: row.id,
            }),
            None => Err((StatusCode::UNAUTHORIZED, "Invalid or revoked API key")),
        }
    }
}