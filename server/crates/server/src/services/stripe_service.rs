use reqwest::Client;
use serde_json::Value;
use std::env;
use uuid::Uuid;

pub struct CheckoutSession {
    pub id: String,
    pub url: String,
}

pub struct StripeService {
    secret_key: String,
    client: Client,
}

impl StripeService {
    pub fn is_configured() -> bool {
        ["STRIPE_SECRET_KEY", "STRIPE_WEBHOOK_SECRET"]
            .iter()
            .all(|key| std::env::var(key).is_ok_and(|value| !value.trim().is_empty()))
    }

    pub fn new() -> Self {
        Self {
            secret_key: env::var("STRIPE_SECRET_KEY").unwrap_or_default(),
            client: Client::new(),
        }
    }

    pub async fn create_checkout_session(
        &self,
        customer_email: &str,
        success_url: &str,
        cancel_url: &str,
        price_id: &str,
        user_id: Uuid,
        plan_id: Uuid,
    ) -> Result<CheckoutSession, String> {
        let params = vec![
            ("mode", "subscription".to_string()),
            ("customer_email", customer_email.to_string()),
            ("success_url", success_url.to_string()),
            ("cancel_url", cancel_url.to_string()),
            ("client_reference_id", user_id.to_string()),
            ("line_items[0][price]", price_id.to_string()),
            ("line_items[0][quantity]", "1".to_string()),
            ("metadata[user_id]", user_id.to_string()),
            ("metadata[plan_id]", plan_id.to_string()),
        ];

        let res = self.client
            .post("https://api.stripe.com/v1/checkout/sessions")
            .bearer_auth(&self.secret_key)
            .form(&params)
            .send()
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;

        let json: Value = res.json().await.map_err(|e| e.to_string())?;
        let id = json["id"].as_str().ok_or("Stripe response did not contain a session ID")?;
        let url = json["url"].as_str().ok_or("Stripe response did not contain a checkout URL")?;

        Ok(CheckoutSession { id: id.to_string(), url: url.to_string() })
    }
}