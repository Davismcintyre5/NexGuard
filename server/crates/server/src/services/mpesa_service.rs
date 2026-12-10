use reqwest::Client;
use serde_json::{json, Value};
use std::env;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chrono::Utc;

pub struct MpesaService {
    client: Client,
    base_url: String,
    consumer_key: String,
    consumer_secret: String,
    shortcode: String,
    passkey: String,
}

impl MpesaService {
    pub fn is_configured() -> bool {
        [
            "MPESA_CONSUMER_KEY",
            "MPESA_CONSUMER_SECRET",
            "MPESA_SHORTCODE",
            "MPESA_PASSKEY",
            "MPESA_TILL_NUMBER",
            "MPESA_CALLBACK_URL",
        ]
        .iter()
        .all(|key| std::env::var(key).is_ok_and(|value| !value.trim().is_empty()))
    }

    pub fn new() -> Self {
        Self {
            client: Client::new(),
            base_url: env::var("MPESA_BASE_URL").unwrap_or_else(|_| "https://api.safaricom.co.ke".into()),
            consumer_key: env::var("MPESA_CONSUMER_KEY").unwrap_or_default(),
            consumer_secret: env::var("MPESA_CONSUMER_SECRET").unwrap_or_default(),
            shortcode: env::var("MPESA_SHORTCODE").unwrap_or_default(),
            passkey: env::var("MPESA_PASSKEY").unwrap_or_default(),
        }
    }

    async fn get_access_token(&self) -> Result<String, String> {
        let url = format!("{}/oauth/v1/generate?grant_type=client_credentials", self.base_url);
        
        let res = self.client
            .get(&url)
            .basic_auth(&self.consumer_key, Some(&self.consumer_secret))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let json: Value = res.json().await.map_err(|e| e.to_string())?;
        json["access_token"].as_str().map(|s| s.to_string()).ok_or("No token found".to_string())
    }

    pub async fn stk_push(&self, phone_number: &str, amount: i32) -> Result<Value, String> {
        let token = self.get_access_token().await?;
        let timestamp = Utc::now().format("%Y%m%d%H%M%S").to_string();
        let password_str = format!("{}{}{}", self.shortcode, self.passkey, timestamp);
        let password = STANDARD.encode(password_str);

        let callback_url = env::var("MPESA_CALLBACK_URL").unwrap_or_default();
        let transaction_type = env::var("MPESA_TRANSACTION_TYPE").unwrap_or_else(|_| "CustomerBuyGoodsOnline".into());

        let payload = json!({
            "BusinessShortCode": self.shortcode,
            "Password": password,
            "Timestamp": timestamp,
            "TransactionType": transaction_type,
            "Amount": amount,
            "PartyA": phone_number,
            "PartyB": env::var("MPESA_TILL_NUMBER").unwrap_or_default(),
            "PhoneNumber": phone_number,
            "CallBackURL": callback_url,
            "AccountReference": "NexGuard",
            "TransactionDesc": "NexGuard Subscription"
        });

        let res = self.client
            .post(format!("{}/mpesa/stkpush/v1/processrequest", self.base_url))
            .bearer_auth(token)
            .json(&payload)
            .send()
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;

        let json: Value = res.json().await.map_err(|e| e.to_string())?;
        Ok(json)
    }

    pub async fn query_stk_status(&self, checkout_request_id: &str) -> Result<Value, String> {
        let token = self.get_access_token().await?;
        let timestamp = Utc::now().format("%Y%m%d%H%M%S").to_string();
        let password = STANDARD.encode(format!("{}{}{}", self.shortcode, self.passkey, timestamp));
        let payload = json!({
            "BusinessShortCode": self.shortcode,
            "Password": password,
            "Timestamp": timestamp,
            "CheckoutRequestID": checkout_request_id,
        });

        let response = self.client
            .post(format!("{}/mpesa/stkpushquery/v1/query", self.base_url))
            .bearer_auth(token)
            .json(&payload)
            .send()
            .await
            .map_err(|error| error.to_string())?
            .error_for_status()
            .map_err(|error| error.to_string())?;

        response.json().await.map_err(|error| error.to_string())
    }
}