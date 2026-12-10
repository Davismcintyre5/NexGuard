use chrono::Utc;
use reqwest::Client;
use serde_json::json;
use sqlx::PgPool;
use std::env;
use tracing::{error, info};

pub async fn run(pool: &PgPool) -> Result<(), Box<dyn std::error::Error>> {
    info!("Running trial expiry check...");

    // 1. Find users whose trial has expired, but are still marked as 'trialing'
    let expired_users = sqlx::query!(
        r#"
        UPDATE subscriptions 
        SET status = 'expired', updated_at = NOW()
        WHERE status = 'trialing' 
          AND trial_expires_at <= NOW()
        RETURNING user_id
        "#
    )
    .fetch_all(pool)
    .await?;

    if expired_users.is_empty() {
        return Ok(());
    }

    info!("Found {} expired trials. Updating and sending emails.", expired_users.len());

    // 2. Setup HDM Bridge Client (using the same logic as the server)
    let hdm_api_key = env::var("HDM_API_KEY").unwrap_or_default();
    let hdm_api_url = env::var("HDM_API_URL").unwrap_or_else(|_| "https://bridgeapi.hdm.co.ke/api".into());
    let client_url = env::var("CLIENT_URL").unwrap_or_else(|_| "http://localhost:3000".into());
    let client = Client::new();

    // 3. Send emails
    for record in expired_users {
        // Fetch user email
        let user = sqlx::query!("SELECT email FROM users WHERE id = $1", record.user_id)
            .fetch_one(pool)
            .await?;

        // Prepare email (using the trial_expiry template)
        let template = r#"
            <h2>Your NexGuard trial has ended</h2>
            <p>Your free trial has expired. To keep your devices protected, please upgrade your account.</p>
            <a href="{{CLIENT_URL}}/app/subscription">Upgrade Now</a>
        "#;
        
        let html_body = template.replace("{{CLIENT_URL}}", &client_url);

        let payload = json!({
            "from": env::var("HDM_FROM_EMAIL").unwrap_or_else(|_| "notifications@nexguard.io".into()),
            "fromName": "NexGuard",
            "to": user.email,
            "subject": "Your NexGuard Trial Has Expired",
            "htmlBody": html_body
        });

        let res = client
            .post(format!("{}/emails/send", hdm_api_url))
            .header("Authorization", format!("Bearer {}", hdm_api_key))
            .json(&payload)
            .send()
            .await;

        match res {
            Ok(response) if response.status().is_success() => {
                info!("Expiry email sent to {}", user.email);
            }
            Ok(response) => {
                error!("HDM Bridge rejected email for {}: {}", user.email, response.status());
            }
            Err(e) => {
                error!("Failed to send email to {}: {}", user.email, e);
            }
        }
    }

    Ok(())
}