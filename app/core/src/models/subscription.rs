use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SubscriptionStatus {
    Trialing,
    Active,
    PastDue,
    Canceled,
    Expired,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SubscriptionInfo {
    pub status: SubscriptionStatus,
    pub trial_expires_at: Option<DateTime<Utc>>,
    pub days_remaining: i64,
    pub features: Vec<String>,
}