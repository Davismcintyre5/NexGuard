use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    db::queries::{payments, plans, settings, subscriptions, users},
    middleware::auth_jwt::AuthUser,
    services::{mpesa_service::MpesaService, stripe_service::StripeService},
    state::AppState,
};

pub async fn get_status(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> impl IntoResponse {
    let sub = subscriptions::get_active_by_user(&state.db, auth_user.user_id).await;

    match sub {
        Ok(Some(s)) => {
            let days_remaining = if s.status == "trialing" {
                if let Some(expiry) = s.trial_expires_at {
                    expiry.signed_duration_since(Utc::now()).num_days().max(0)
                } else {
                    0
                }
            } else {
                0
            };

            (
                StatusCode::OK,
                Json(json!({
                    "status": s.status,
                    "trial_expires_at": s.trial_expires_at,
                    "days_remaining": days_remaining,
                    "provider": s.provider,
                    "plan_id": s.plan_id,
                    "plan_name": s.plan_name,
                })),
            )
        }
        Ok(None) => (
            StatusCode::OK,
            Json(json!({
                "status": "free",
                "trial_expires_at": null,
                "days_remaining": 0,
                "provider": null,
                "plan_id": null,
                "plan_name": "Free"
            }))
        ),
        Err(error) => {
            tracing::error!("Failed to load subscription status: {}", error);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Database error"})))
        }
    }
}

#[derive(Deserialize)]
pub struct CheckoutPayload {
    plan_id: Uuid,
    payment_method: String,
    phone_number: Option<String>,
}

pub async fn create_checkout(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<CheckoutPayload>,
) -> impl IntoResponse {
    let app_settings = match settings::get_settings(&state.db).await {
        Ok(settings) => settings,
        Err(error) => {
            tracing::error!("Failed to load payment settings: {}", error);
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Unable to verify payment methods"})));
        }
    };

    let plans = match plans::list_plans(&state.db).await {
        Ok(plans) => plans,
        Err(error) => {
            tracing::error!("Failed to load plans for checkout: {}", error);
            return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Unable to load plans"})));
        }
    };

    let Some(plan) = plans.into_iter().find(|plan| plan.id == payload.plan_id && plan.is_active) else {
        return (StatusCode::NOT_FOUND, Json(json!({"error": "Plan is unavailable"})));
    };
    if plan.price <= 0.0 {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "This plan does not require checkout"})));
    }

    match payload.payment_method.as_str() {
        "stripe" => {
            if !app_settings.stripe_enabled {
                return (StatusCode::FORBIDDEN, Json(json!({"error": "Stripe payments are disabled"})));
            }
            if !StripeService::is_configured() {
                return (StatusCode::SERVICE_UNAVAILABLE, Json(json!({"error": "Stripe payments are not configured"})));
            }
            let Some(price_id) = plan.stripe_price_id.as_deref().filter(|value| !value.trim().is_empty()) else {
                return (StatusCode::BAD_REQUEST, Json(json!({"error": "This plan is not configured for Stripe"})));
            };
            let user = match users::find_by_id(&state.db, auth_user.user_id).await {
                Ok(Some(user)) => user,
                Ok(None) => return (StatusCode::UNAUTHORIZED, Json(json!({"error": "User not found"}))),
                Err(error) => {
                    tracing::error!("Failed to load checkout user: {}", error);
                    return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Unable to start checkout"})));
                }
            };

            let stripe = StripeService::new();
            let success_url = format!(
                "{}/app/checkout?checkout=success&session_id={{CHECKOUT_SESSION_ID}}",
                state.config.client_url
            );
            let cancel_url = format!("{}/app/checkout?checkout=cancel", state.config.client_url);
            match stripe.create_checkout_session(
                &user.email,
                &success_url,
                &cancel_url,
                price_id,
                auth_user.user_id,
                plan.id,
            ).await {
                Ok(session) => {
                    if let Err(error) = payments::create_pending_payment(
                        &state.db,
                        auth_user.user_id,
                        plan.id,
                        plan.price,
                        "USD",
                        "stripe",
                        &session.id,
                    ).await {
                        tracing::error!("Failed to record Stripe checkout: {}", error);
                        return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Unable to record checkout"})));
                    }
                    (StatusCode::OK, Json(json!({
                        "payment_method": "stripe",
                        "checkout_url": session.url,
                    })))
                }
                Err(error) => {
                    tracing::error!("Stripe checkout failed: {}", error);
                    (StatusCode::BAD_GATEWAY, Json(json!({"error": "Unable to start Stripe checkout"})))
                }
            }
        }
        "mpesa" => {
            if !app_settings.mpesa_enabled {
                return (StatusCode::FORBIDDEN, Json(json!({"error": "M-Pesa payments are disabled"})));
            }
            if !MpesaService::is_configured() {
                return (StatusCode::SERVICE_UNAVAILABLE, Json(json!({"error": "M-Pesa payments are not configured"})));
            }
            let Some(phone_number) = payload.phone_number.as_deref().and_then(normalize_ke_phone) else {
                return (StatusCode::BAD_REQUEST, Json(json!({"error": "Enter a valid Kenyan mobile number"})));
            };
            let Some(kes_amount) = convert_usd_to_kes(plan.price, app_settings.usd_to_kes) else {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({
                        "error": "The converted M-Pesa amount is outside the supported range"
                    })),
                );
            };

            let mpesa = MpesaService::new();
            match mpesa.stk_push(&phone_number, kes_amount).await {
                Ok(response) if response["ResponseCode"].as_str() == Some("0") ||
                    response["ResponseCode"].as_i64() == Some(0) => {
                    let Some(checkout_request_id) = response["CheckoutRequestID"].as_str() else {
                        tracing::error!("M-Pesa accepted STK push without a checkout request ID");
                        return (StatusCode::BAD_GATEWAY, Json(json!({"error": "M-Pesa did not return a payment request ID"})));
                    };
                    if let Err(error) = payments::create_pending_payment(
                        &state.db,
                        auth_user.user_id,
                        plan.id,
                        kes_amount as f64,
                        "KES",
                        "mpesa",
                        checkout_request_id,
                    ).await {
                        tracing::error!("Failed to record M-Pesa checkout: {}", error);
                        return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": "Unable to record payment request"})));
                    }
                    (StatusCode::OK, Json(json!({
                        "payment_method": "mpesa",
                        "status": "pending",
                        "message": "Approve the M-Pesa payment prompt on your phone.",
                    })))
                }
                Ok(response) => {
                    tracing::warn!("M-Pesa rejected STK push: {}", response["ResponseDescription"]);
                    (StatusCode::BAD_GATEWAY, Json(json!({"error": "M-Pesa could not start the payment request"})))
                }
                Err(error) => {
                    tracing::error!("M-Pesa STK push failed: {}", error);
                    (StatusCode::BAD_GATEWAY, Json(json!({"error": "Unable to start M-Pesa payment"})))
                }
            }
        }
        _ => (StatusCode::BAD_REQUEST, Json(json!({"error": "Unsupported payment method"}))),
    }
}

fn normalize_ke_phone(value: &str) -> Option<String> {
    let digits: String = value.chars().filter(char::is_ascii_digit).collect();
    let mobile_prefix = |number: &str, index: usize| {
        matches!(number.as_bytes().get(index), Some(b'1' | b'7'))
    };

    if digits.len() == 10 && digits.starts_with('0') && mobile_prefix(&digits, 1) {
        Some(format!("254{}", &digits[1..]))
    } else if digits.len() == 12 && digits.starts_with("254") && mobile_prefix(&digits, 3) {
        Some(digits)
    } else {
        None
    }
}

fn convert_usd_to_kes(price_usd: f64, usd_to_kes: f64) -> Option<i32> {
    let amount = (price_usd * usd_to_kes).round();
    (amount.is_finite() && (1.0..=i32::MAX as f64).contains(&amount)).then_some(amount as i32)
}

#[cfg(test)]
mod tests {
    use super::{convert_usd_to_kes, normalize_ke_phone};

    #[test]
    fn converts_usd_prices_to_whole_kes() {
        assert_eq!(convert_usd_to_kes(10.0, 130.07), Some(1301));
        assert_eq!(convert_usd_to_kes(1.0, 130.07), Some(130));
    }

    #[test]
    fn rejects_converted_mpesa_amounts_outside_supported_range() {
        assert_eq!(convert_usd_to_kes(0.001, 130.07), None);
        assert_eq!(convert_usd_to_kes(f64::INFINITY, 130.07), None);
        assert_eq!(convert_usd_to_kes(1.0, i32::MAX as f64 + 1.0), None);
    }

    #[test]
    fn normalizes_local_kenyan_mobile_numbers() {
        assert_eq!(normalize_ke_phone("0712 345 678"), Some("254712345678".into()));
        assert_eq!(normalize_ke_phone("+254 712 345 678"), Some("254712345678".into()));
    }

    #[test]
    fn rejects_non_kenyan_or_invalid_mobile_numbers() {
        assert_eq!(normalize_ke_phone("0712 345 67"), None);
        assert_eq!(normalize_ke_phone("254812345678"), None);
        assert_eq!(normalize_ke_phone("+1 212 555 0100"), None);
    }
}