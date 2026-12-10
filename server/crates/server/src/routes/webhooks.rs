use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use hmac::{Hmac, Mac};
use serde_json::{json, Value};
use sha2::Sha256;
use tracing::{info, warn};

use crate::{
    db::queries::payments,
    services::mpesa_service::MpesaService,
    state::AppState,
};

type HmacSha256 = Hmac<Sha256>;

pub async fn stripe_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> impl IntoResponse {
    let Some(secret) = std::env::var("STRIPE_WEBHOOK_SECRET").ok().filter(|value| !value.is_empty()) else {
        return (StatusCode::SERVICE_UNAVAILABLE, Json(json!({"error": "Stripe webhooks are not configured"})));
    };

    if !verify_stripe_signature(&headers, &body, &secret) {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid webhook signature"})));
    }

    let event: Value = match serde_json::from_slice(&body) {
        Ok(event) => event,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({"error": "Invalid webhook payload"}))),
    };

    let event_type = event["type"].as_str().unwrap_or_default();
    let session = &event["data"]["object"];
    let Some(session_id) = session["id"].as_str() else {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "Missing checkout session ID"})));
    };

    let settlement = match event_type {
        "checkout.session.completed" if session["payment_status"].as_str() == Some("paid") => {
            let provider_ref = session["payment_intent"].as_str();
            payments::settle_pending_payment(
                &state.db, "stripe", session_id, "success", provider_ref, None,
            ).await
        }
        "checkout.session.async_payment_failed" | "checkout.session.expired" => {
            payments::settle_pending_payment(
                &state.db, "stripe", session_id, "failed", None, None,
            ).await
        }
        _ => {
            info!("Ignoring Stripe event type: {}", event_type);
            return (StatusCode::OK, Json(json!({"received": true})));
        }
    };

    match settlement {
        Ok(_) => (StatusCode::OK, Json(json!({"received": true}))),
        Err(error) => {
            tracing::error!("Failed to settle Stripe checkout: {}", error);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Unable to process payment event"})))
        }
    }
}

pub async fn mpesa_callback(
    State(state): State<AppState>,
    Json(payload): Json<Value>,
) -> impl IntoResponse {
    let callback = &payload["Body"]["stkCallback"];
    let Some(checkout_request_id) = callback["CheckoutRequestID"].as_str() else {
        return (StatusCode::BAD_REQUEST, Json(json!({"ResultCode": 1, "ResultDesc": "Missing checkout request ID"})));
    };

    let callback_succeeded = callback["ResultCode"].as_i64() == Some(0) ||
        callback["ResultCode"].as_str() == Some("0");

    if !callback_succeeded {
        return match payments::settle_pending_payment(
            &state.db, "mpesa", checkout_request_id, "failed", None, None,
        ).await {
            Ok(_) => (StatusCode::OK, Json(json!({"ResultCode": 0, "ResultDesc": "Acknowledged"}))),
            Err(error) => {
                tracing::error!("Failed to record M-Pesa failure: {}", error);
                (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"ResultCode": 1, "ResultDesc": "Processing failed"})))
            }
        };
    }

    let mpesa = MpesaService::new();
    let query = match mpesa.query_stk_status(checkout_request_id).await {
        Ok(query) => query,
        Err(error) => {
            tracing::error!("Unable to verify M-Pesa transaction: {}", error);
            return (StatusCode::BAD_GATEWAY, Json(json!({"ResultCode": 1, "ResultDesc": "Could not verify transaction"})));
        }
    };
    let query_succeeded = query["ResultCode"].as_i64() == Some(0) ||
        query["ResultCode"].as_str() == Some("0");
    if !query_succeeded {
        warn!("M-Pesa callback was not confirmed by transaction query");
        return (StatusCode::BAD_REQUEST, Json(json!({"ResultCode": 1, "ResultDesc": "Transaction not confirmed"})));
    }

    let metadata = &callback["CallbackMetadata"]["Item"];
    let items = metadata.as_array().cloned().unwrap_or_default();
    let amount = items.iter()
        .find(|item| item["Name"].as_str() == Some("Amount"))
        .and_then(|item| item["Value"].as_f64());
    let receipt = items.iter()
        .find(|item| item["Name"].as_str() == Some("MpesaReceiptNumber"))
        .and_then(|item| item["Value"].as_str());
    let (Some(amount), Some(receipt)) = (amount, receipt) else {
        return (StatusCode::BAD_REQUEST, Json(json!({"ResultCode": 1, "ResultDesc": "Missing payment amount or receipt"})));
    };

    match payments::settle_pending_payment(
        &state.db,
        "mpesa",
        checkout_request_id,
        "success",
        Some(receipt),
        Some(amount),
    ).await {
        Ok(true) => (StatusCode::OK, Json(json!({"ResultCode": 0, "ResultDesc": "Payment processed"}))),
        Ok(false) => {
            warn!("M-Pesa callback did not match a pending payment or expected amount");
            (StatusCode::BAD_REQUEST, Json(json!({"ResultCode": 1, "ResultDesc": "Payment record or amount mismatch"})))
        }
        Err(error) => {
            tracing::error!("Failed to settle M-Pesa payment: {}", error);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"ResultCode": 1, "ResultDesc": "Processing failed"})))
        }
    }
}

pub async fn hdm_webhook(
    Json(payload): Json<Value>,
) -> impl IntoResponse {
    info!("Received HDM Delivery Status: {:?}", payload);
    (StatusCode::OK, Json(json!({"received": true})))
}

fn verify_stripe_signature(headers: &HeaderMap, body: &[u8], secret: &str) -> bool {
    let Some(signature) = headers.get("stripe-signature").and_then(|value| value.to_str().ok()) else {
        return false;
    };

    let mut timestamp = None;
    let mut signatures = Vec::new();
    for item in signature.split(',') {
        if let Some(value) = item.strip_prefix("t=") {
            timestamp = value.parse::<i64>().ok();
        } else if let Some(value) = item.strip_prefix("v1=") {
            signatures.push(value);
        }
    }

    let Some(timestamp) = timestamp else { return false; };
    let age = Utc::now().timestamp().saturating_sub(timestamp).abs();
    if age > 300 || signatures.is_empty() {
        return false;
    }

    let mut mac = match HmacSha256::new_from_slice(secret.as_bytes()) {
        Ok(mac) => mac,
        Err(_) => return false,
    };
    mac.update(timestamp.to_string().as_bytes());
    mac.update(b".");
    mac.update(body);

    signatures.into_iter().any(|signature| {
        let Ok(signature) = hex::decode(signature) else { return false; };
        let candidate = mac.clone();
        candidate.verify_slice(&signature).is_ok()
    })
}

#[cfg(test)]
mod tests {
    use super::{verify_stripe_signature, HmacSha256};
    use axum::http::{HeaderMap, HeaderValue};
    use hmac::Mac;

    fn signed_header(secret: &str, body: &[u8], timestamp: i64) -> HeaderValue {
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(timestamp.to_string().as_bytes());
        mac.update(b".");
        mac.update(body);
        HeaderValue::from_str(&format!("t={},v1={}", timestamp, hex::encode(mac.finalize().into_bytes()))).unwrap()
    }

    #[test]
    fn accepts_recent_valid_stripe_signature() {
        let body = br#"{"type":"checkout.session.completed"}"#;
        let mut headers = HeaderMap::new();
        headers.insert("stripe-signature", signed_header("test-secret", body, chrono::Utc::now().timestamp()));

        assert!(verify_stripe_signature(&headers, body, "test-secret"));
    }

    #[test]
    fn rejects_invalid_and_expired_stripe_signatures() {
        let body = br#"{"type":"checkout.session.completed"}"#;
        let mut invalid_headers = HeaderMap::new();
        invalid_headers.insert("stripe-signature", signed_header("test-secret", body, chrono::Utc::now().timestamp()));
        assert!(!verify_stripe_signature(&invalid_headers, b"tampered", "test-secret"));

        let mut expired_headers = HeaderMap::new();
        expired_headers.insert("stripe-signature", signed_header("test-secret", body, chrono::Utc::now().timestamp() - 301));
        assert!(!verify_stripe_signature(&expired_headers, body, "test-secret"));
    }
}
