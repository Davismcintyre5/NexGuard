use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde_json::json;

use crate::{
    db::queries::{downloads, legal, plans, settings},
    services::{mpesa_service::MpesaService, stripe_service::StripeService},
    state::AppState,
};

pub async fn get_app_config(State(state): State<AppState>) -> impl IntoResponse {
    let result = tokio::try_join!(
        settings::get_settings(&state.db),
        plans::list_plans(&state.db),
        legal::list_legal(&state.db),
        downloads::get_all(&state.db),
    );

    match result {
        Ok((settings, plans, legal, downloads)) => {
            let public_downloads: Vec<_> = downloads
                .into_iter()
                .filter(|item| item.get("enabled").and_then(|enabled| enabled.as_bool()).unwrap_or(false))
                .map(|item| {
                    json!({
                        "id": item["id"],
                        "name": item["name"],
                        "type": item["type"],
                        "version": item["version"],
                        "arch": item["arch"],
                        "link": item["link"],
                        "size": item["size"],
                        "minOS": item["minOS"],
                        "releaseNotes": item["releaseNotes"],
                    })
                })
                .collect();

            let public_plans: Vec<_> = plans
                .into_iter()
                .filter(|plan| plan.is_active)
                .map(|plan| {
                    json!({
                        "id": plan.id,
                        "name": plan.name,
                        "price": plan.price,
                        "billing_cycle": plan.billing_cycle,
                        "stripe_available": plan.stripe_price_id.as_deref().is_some_and(|price_id| !price_id.trim().is_empty()),
                        "mpesa_available": plan.price > 0.0
                            && (plan.price * settings.usd_to_kes).round() >= 1.0
                            && (plan.price * settings.usd_to_kes).round() <= i32::MAX as f64,
                    })
                })
                .collect();

            let public_legal: Vec<_> = legal
                .into_iter()
                .filter(|document| document.is_published)
                .map(|document| {
                    json!({
                        "slug": document.slug,
                        "title": document.title,
                        "content": document.content,
                        "version": document.version,
                        "updated_at": document.updated_at,
                    })
                })
                .collect();

            (
                StatusCode::OK,
                Json(json!({
                    "settings": {
                        "app_name": settings.app_name,
                        "tagline": settings.tagline,
                        "support_email": settings.support_email,
                        "support_phone": settings.support_phone,
                        "contact_email": settings.contact_email,
                        "logo_url": settings.logo_url,
                        "favicon_url": settings.favicon_url,
                        "trial_length_days": settings.trial_length_days,
                        "default_currency": settings.default_currency,
                        "usd_to_kes": settings.usd_to_kes,
                    },
                    "downloads": public_downloads,
                    "legal": public_legal,
                    "plans": public_plans,
                    "payment_methods": {
                        "stripe": settings.stripe_enabled && StripeService::is_configured(),
                        "mpesa": settings.mpesa_enabled && MpesaService::is_configured(),
                    },
                })),
            )
        }
        Err(error) => {
            tracing::error!("Failed to load public app config: {}", error);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Failed to load public app config"})),
            )
        }
    }
}
