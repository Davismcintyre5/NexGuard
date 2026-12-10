use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub is_admin: bool,
    pub is_verified: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Subscription {
    pub id: Uuid,
    pub user_id: Uuid,
    pub status: String,
    pub trial_expires_at: Option<DateTime<Utc>>,
    pub provider: Option<String>,
    pub provider_ref: Option<String>,
    pub plan_id: Option<Uuid>,
    pub plan_name: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ApiKey {
    pub id: Uuid,
    pub user_id: Uuid,
    pub key_prefix: String,
    pub key_hash: String,
    pub label: Option<String>,
    pub created_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct AppSettings {
    pub app_name: String,
    pub tagline: String,
    pub support_email: String,
    pub support_phone: Option<String>,
    pub contact_email: String,
    pub logo_url: Option<String>,
    pub favicon_url: Option<String>,
    pub trial_length_days: i32,
    pub stripe_enabled: bool,
    pub mpesa_enabled: bool,
    pub default_currency: String,
    pub usd_to_kes: f64,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Plan {
    pub id: Uuid,
    pub name: String,
    pub price: f64,
    pub billing_cycle: String,
    pub stripe_price_id: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct LegalDocument {
    pub id: Uuid,
    pub slug: String,
    pub title: String,
    pub content: String,
    pub version: String,
    pub is_published: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Payment {
    pub id: Uuid,
    pub user_id: Uuid,
    pub amount: f64,
    pub currency: String,
    pub provider: String,
    pub transaction_id: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}