use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde_json::json;

use crate::{state::AppState, db::queries::telemetry, middleware::auth_jwt::AuthUser};

pub async fn get_my_events(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> impl IntoResponse {
    // Fetch the last 50 blocked threats for this specific user
    match telemetry::get_events_for_user(&state.db, auth_user.user_id, 50).await {
        Ok(events) => (StatusCode::OK, Json(json!(events))),
        Err(e) => {
            tracing::error!("Failed to fetch telemetry events: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"})))
        }
    }
}