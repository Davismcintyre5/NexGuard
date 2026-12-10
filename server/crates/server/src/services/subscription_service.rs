use uuid::Uuid;
use chrono::{Duration, Utc};
use sqlx::PgPool;
use crate::{db::queries::subscriptions, services::notification_service::NotificationService};

pub struct SubscriptionService;

impl SubscriptionService {
    pub async fn start_trial(pool: &PgPool, user_id: Uuid, email: &str, trial_days: i64, client_url: &str) -> Result<(), sqlx::Error> {
        let expires_at = Utc::now() + Duration::days(trial_days);
        
        subscriptions::create_trial(pool, user_id, expires_at).await?;

        // Fire and forget welcome email
        let notifier = NotificationService::new();
        let email_clone = email.to_string();
        let client_url_clone = client_url.to_string();
        tokio::spawn(async move {
            notifier.send_welcome_email(&email_clone, trial_days as i32, &client_url_clone).await;
        });

        Ok(())
    }

    pub async fn activate_subscription(pool: &PgPool, user_id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"UPDATE subscriptions SET status = 'active', updated_at = NOW() WHERE user_id = $1"#,
            user_id
        )
        .execute(pool)
        .await?;

        Ok(())
    }
}