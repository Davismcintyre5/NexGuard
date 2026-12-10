use reqwest::Client;
use serde_json::json;
use std::env;
use tracing::{error, info};

pub struct NotificationService {
    api_key: String,
    api_url: String,
    from_email: String,
    from_name: String,
    client: Client,
}

impl NotificationService {
    pub fn new() -> Self {
        Self {
            api_key: env::var("HDM_API_KEY").unwrap_or_default(),
            api_url: env::var("HDM_API_URL").unwrap_or_else(|_| "https://bridgeapi.hdm.co.ke/api".into()),
            from_email: env::var("HDM_FROM_EMAIL").unwrap_or_else(|_| "notifications@nexguard.io".into()),
            from_name: env::var("HDM_FROM_NAME").unwrap_or_else(|_| "NexGuard".into()),
            client: Client::new(),
        }
    }

    pub async fn send_verify_email(&self, to_email: &str, token: &str, client_url: &str) {
        let html = include_str!("../email_templates/verify_email.html")
            .replace("{{TOKEN}}", token)
            .replace("{{CLIENT_URL}}", client_url);
        self.send(to_email, "Verify your NexGuard account", &html).await;
    }

    pub async fn send_welcome_email(&self, to_email: &str, trial_days: i32, client_url: &str) {
        let html = include_str!("../email_templates/welcome.html")
            .replace("{{TRIAL_DAYS}}", &trial_days.to_string())
            .replace("{{CLIENT_URL}}", client_url);
        self.send(to_email, "Welcome to NexGuard", &html).await;
    }

    pub async fn send_trial_expiry_email(&self, to_email: &str, days_left: i32, client_url: &str) {
        let html = include_str!("../email_templates/trial_expiry.html")
            .replace("{{DAYS_LEFT}}", &days_left.to_string())
            .replace("{{CLIENT_URL}}", client_url);
        self.send(to_email, "Your NexGuard Trial is Ending Soon", &html).await;
    }

    pub async fn send_forgot_password_email(&self, to_email: &str, token: &str, client_url: &str) {
        let html = include_str!("../email_templates/forgot_password.html")
            .replace("{{TOKEN}}", token)
            .replace("{{CLIENT_URL}}", client_url);
        self.send(to_email, "Reset your NexGuard password", &html).await;
    }

    pub async fn send_payment_received_email(
        &self, to_email: &str, amount: &str, provider: &str, transaction_id: &str, next_date: &str, client_url: &str
    ) {
        let html = include_str!("../email_templates/payment_received.html")
            .replace("{{AMOUNT}}", amount)
            .replace("{{PROVIDER}}", provider)
            .replace("{{TRANSACTION_ID}}", transaction_id)
            .replace("{{NEXT_BILLING_DATE}}", next_date)
            .replace("{{CLIENT_URL}}", client_url);
        self.send(to_email, "Payment Receipt - NexGuard", &html).await;
    }

    pub async fn send_subscription_active_email(
        &self, to_email: &str, plan_name: &str, next_date: &str, client_url: &str
    ) {
        let html = include_str!("../email_templates/subscription_active.html")
            .replace("{{PLAN_NAME}}", plan_name)
            .replace("{{NEXT_BILLING_DATE}}", next_date)
            .replace("{{CLIENT_URL}}", client_url);
        self.send(to_email, "Your NexGuard Subscription is Active", &html).await;
    }

    async fn send(&self, to: &str, subject: &str, html_body: &str) {
        let payload = json!({
            "from": self.from_email,
            "fromName": self.from_name,
            "to": to,
            "subject": subject,
            "htmlBody": html_body
        });

        let res = self.client
            .post(format!("{}/emails/send", self.api_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&payload)
            .send()
            .await;

        match res {
            Ok(r) if r.status().is_success() => info!("Email '{}' sent to {}", subject, to),
            Ok(r) => error!("HDM rejected email to {}: {:?}", to, r.text().await),
            Err(e) => error!("HDM connection failed: {}", e),
        }
    }
}