use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde::Deserialize;
use serde_json::json;
use jsonwebtoken::{decode, DecodingKey, Validation};
use chrono::{Duration, Utc};

use crate::{
    state::AppState,
    db::queries::{users, settings},
    middleware::auth_jwt::AuthUser,
    services::{
        auth_service::{AuthService, VerifyClaims}, 
        subscription_service::SubscriptionService, 
        notification_service::NotificationService
    },
};

#[derive(Deserialize)]
pub struct AuthPayload {
    email: String,
    password: String,
}

#[derive(Deserialize)]
pub struct VerifyPayload {
    token: String,
}

#[derive(Deserialize)]
pub struct RefreshPayload {
    refreshToken: String,
}

#[derive(Deserialize)]
pub struct ForgotPasswordPayload {
    email: String,
}

#[derive(Deserialize)]
pub struct ResetPasswordPayload {
    token: String,
    new_password: String,
}

// 1. SIGNUP
pub async fn signup(
    State(state): State<AppState>,
    Json(payload): Json<AuthPayload>,
) -> impl IntoResponse {
    if let Ok(Some(_)) = users::find_by_email(&state.db, &payload.email).await {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "Email already in use"})));
    }

    let hash = match AuthService::hash_password(&payload.password) {
        Ok(h) => h,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Failed to hash password"}))),
    };

    let user_id = match users::create_user(&state.db, &payload.email, &hash).await {
        Ok(id) => id,
        Err(e) => {
            tracing::error!("DB error during signup: {}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"})));
        }
    };

    let token = match AuthService::generate_verify_token(user_id, &state.config.jwt_secret) {
        Ok(t) => t,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Failed to generate token"}))),
    };

    let notifier = NotificationService::new();
    notifier.send_verify_email(&payload.email, &token, &state.config.client_url).await;

    (StatusCode::CREATED, Json(json!({"message": "User created. Please check your email to verify."})))
}

// 2. LOGIN
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<AuthPayload>,
) -> impl IntoResponse {
    let user = match users::find_by_email(&state.db, &payload.email).await {
        Ok(Some(u)) => u,
        _ => return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Invalid credentials"}))),
    };

    if !AuthService::verify_password(&payload.password, &user.password_hash) {
        return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Invalid credentials"})));
    }

    if !user.is_verified {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "Please verify your email address before logging in."})));
    }

    let token = match AuthService::generate_jwt(user.id, user.is_admin, &state.config.jwt_secret) {
        Ok(t) => t,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Failed to generate token"}))),
    };

    let raw_refresh = AuthService::generate_refresh_token();
    let refresh_hash = AuthService::hash_refresh_token(&raw_refresh);
    let expires_at = Utc::now() + Duration::days(7);

    let _ = sqlx::query!(
        r#"INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, $3)"#,
        user.id, refresh_hash, expires_at
    ).execute(&state.db).await;

    (StatusCode::OK, Json(json!({
        "token": token,
        "refreshToken": raw_refresh,
        "user": {
            "id": user.id,
            "email": user.email,
            "is_admin": user.is_admin
        }
    })))
}

// 3. REFRESH TOKEN
pub async fn refresh(
    State(state): State<AppState>,
    Json(payload): Json<RefreshPayload>,
) -> impl IntoResponse {
    let refresh_hash = AuthService::hash_refresh_token(&payload.refreshToken);

    let record = sqlx::query!(
        r#"SELECT user_id FROM refresh_tokens WHERE token_hash = $1 AND expires_at > NOW()"#,
        refresh_hash
    ).fetch_optional(&state.db).await;

    match record {
        Ok(Some(row)) => {
            let user = match users::find_by_id(&state.db, row.user_id).await {
                Ok(Some(u)) => u,
                _ => return (StatusCode::UNAUTHORIZED, Json(json!({"error": "User not found"}))),
            };

            let token = match AuthService::generate_jwt(user.id, user.is_admin, &state.config.jwt_secret) {
                Ok(t) => t,
                Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Failed to generate token"}))),
            };

            let new_raw = AuthService::generate_refresh_token();
            let new_hash = AuthService::hash_refresh_token(&new_raw);
            let new_expiry = Utc::now() + Duration::days(7);

            let _ = sqlx::query!(r#"DELETE FROM refresh_tokens WHERE token_hash = $1"#, refresh_hash).execute(&state.db).await;
            let _ = sqlx::query!(
                r#"INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, $3)"#,
                user.id, new_hash, new_expiry
            ).execute(&state.db).await;

            (StatusCode::OK, Json(json!({
                "accessToken": token,
                "refreshToken": new_raw
            })))
        },
        _ => (StatusCode::UNAUTHORIZED, Json(json!({"error": "Invalid or expired refresh token"}))),
    }
}

// 4. VERIFY EMAIL
pub async fn verify_email(
    State(state): State<AppState>,
    Json(payload): Json<VerifyPayload>,
) -> impl IntoResponse {
    let token_data = match decode::<VerifyClaims>(
        &payload.token,
        &DecodingKey::from_secret(state.config.jwt_secret.as_bytes()),
        &Validation::default(),
    ) {
        Ok(data) => data,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid or expired token"}))),
    };

    if token_data.claims.purpose != "verify_email" {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid token purpose"})));
    }

    if let Err(_) = users::verify_user(&state.db, token_data.claims.sub).await {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"})));
    }

    let user = match users::find_by_id(&state.db, token_data.claims.sub).await {
        Ok(Some(user)) => user,
        Ok(None) => return (StatusCode::NOT_FOUND, Json(json!({"error": "User not found"}))),
        Err(e) => {
            tracing::error!("DB error loading verified user: {}", e);
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"})));
        }
    };

    let trial_days = match settings::get_settings(&state.db).await {
        Ok(s) => s.trial_length_days as i64,
        Err(_) => 14,
    };

    let _ = SubscriptionService::start_trial(
        &state.db, 
        token_data.claims.sub, 
        &user.email,
        trial_days, 
        &state.config.client_url
    ).await;

    (StatusCode::OK, Json(json!({"message": "Email verified successfully. You can now log in."})))
}

// 5. GET ME
pub async fn get_me(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> impl IntoResponse {
    match users::find_by_id(&state.db, auth_user.user_id).await {
        Ok(Some(user)) => (StatusCode::OK, Json(json!({
            "id": user.id,
            "email": user.email,
            "is_admin": user.is_admin,
            "is_verified": user.is_verified,
            "created_at": user.created_at
        }))),
        _ => (StatusCode::NOT_FOUND, Json(json!({"error": "User not found"}))),
    }
}

// 6. FORGOT PASSWORD
pub async fn forgot_password(
    State(state): State<AppState>,
    Json(payload): Json<ForgotPasswordPayload>,
) -> impl IntoResponse {
    if let Ok(Some(user)) = users::find_by_email(&state.db, &payload.email).await {
        if let Ok(token) = AuthService::generate_reset_token(user.id, &state.config.jwt_secret) {
            let notifier = NotificationService::new();
            notifier.send_forgot_password_email(&user.email, &token, &state.config.client_url).await;
        }
    }

    (StatusCode::OK, Json(json!({"message": "If an account exists, a reset link has been sent."})))
}

// 7. RESET PASSWORD
pub async fn reset_password(
    State(state): State<AppState>,
    Json(payload): Json<ResetPasswordPayload>,
) -> impl IntoResponse {
    let token_data = match decode::<VerifyClaims>(
        &payload.token,
        &DecodingKey::from_secret(state.config.jwt_secret.as_bytes()),
        &Validation::default(),
    ) {
        Ok(data) => data,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid or expired token"}))),
    };

    if token_data.claims.purpose != "reset_password" {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid token purpose"})));
    }

    let hash = match AuthService::hash_password(&payload.new_password) {
        Ok(h) => h,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Failed to hash password"}))),
    };

    if let Err(_) = users::update_password(&state.db, token_data.claims.sub, &hash).await {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"})));
    }

    (StatusCode::OK, Json(json!({"message": "Password reset successfully. You can now log in."})))
}