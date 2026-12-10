use chrono::{Duration, Utc};
use jsonwebtoken::{encode, EncodingKey, Header};
use nexguard_core::{crypto::hashing, models::auth::Claims, errors::CoreError};
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use rand::{distributions::Alphanumeric, Rng};

#[derive(Debug, Serialize, Deserialize)]
pub struct VerifyClaims {
    pub sub: Uuid,
    pub exp: usize,
    pub purpose: String,
}

pub struct AuthService;

impl AuthService {
    pub fn hash_password(password: &str) -> Result<String, CoreError> {
        hashing::hash_password(password)
    }

    pub fn verify_password(password: &str, hash: &str) -> bool {
        hashing::verify_password(password, hash)
    }

    // Access token (15 minutes)
    pub fn generate_jwt(user_id: Uuid, is_admin: bool, secret: &str) -> Result<String, String> {
        let expiration = Utc::now()
            .checked_add_signed(Duration::minutes(15))
            .expect("valid timestamp")
            .timestamp() as usize;

        let claims = Claims { sub: user_id, exp: expiration, is_admin };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .map_err(|e| e.to_string())
    }

    // Verification token (24 hours)
    pub fn generate_verify_token(user_id: Uuid, secret: &str) -> Result<String, String> {
        let expiration = Utc::now()
            .checked_add_signed(Duration::hours(24))
            .expect("valid timestamp")
            .timestamp() as usize;

        let claims = VerifyClaims { sub: user_id, exp: expiration, purpose: "verify_email".to_string() };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .map_err(|e| e.to_string())
    }

    // Reset password token (1 hour)
    pub fn generate_reset_token(user_id: Uuid, secret: &str) -> Result<String, String> {
        let expiration = Utc::now()
            .checked_add_signed(Duration::hours(1))
            .expect("valid timestamp")
            .timestamp() as usize;

        let claims = VerifyClaims { sub: user_id, exp: expiration, purpose: "reset_password".to_string() };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .map_err(|e| e.to_string())
    }

    pub fn generate_refresh_token() -> String {
        rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(64)
            .map(char::from)
            .collect()
    }

    pub fn hash_refresh_token(token: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(token.as_bytes());
        format!("{:x}", hasher.finalize())
    }
}