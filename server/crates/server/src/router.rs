use axum::{
    routing::{get, post, put, delete},
    Router,
};
use tower_http::trace::TraceLayer;

use crate::{
    middleware::cors::build_cors,
    routes::{
        admin, auth, health, keys, protect, public, subscription, support, telemetry, webhooks,
    },
    state::AppState,
};

pub fn build_router(state: AppState) -> Router {
    let cors = build_cors(&state.config);

    Router::new()
        // Root & Public Routes
        .route("/", get(health::root_info))
        .route("/health", get(health::health_check))
        .route("/api/config", get(public::get_app_config)) // <-- Public config (plans, legal, downloads)
        .route("/api/support", get(support::api_info))
        .route("/api/auth/signup", post(auth::signup))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/verify", post(auth::verify_email))
        .route("/api/auth/refresh", post(auth::refresh))
        .route("/api/auth/forgot-password", post(auth::forgot_password))
        .route("/api/auth/reset-password", post(auth::reset_password))

        // Webhooks
        .route("/webhooks/stripe", post(webhooks::stripe_webhook))
        .route("/webhooks/mpesa", post(webhooks::mpesa_callback))
        .route("/webhooks/hdm", post(webhooks::hdm_webhook))

        // Authenticated Client Routes
        .route("/api/auth/me", get(auth::get_me))
        .route("/api/subscription/status", get(subscription::get_status))
        .route("/api/subscription/checkout", post(subscription::create_checkout))
        .route("/api/keys", get(keys::list_keys).post(keys::create_key))
        .route("/api/keys/:id", delete(keys::revoke_key))
        .route("/api/telemetry/events", get(telemetry::get_my_events))

        // Admin Routes
        .route("/admin/stats", get(admin::get_stats))
        .route("/admin/health", get(admin::get_health))
        .route("/admin/users", get(admin::list_users))
        .route("/admin/users/:id", delete(admin::hard_delete_user))
        .route("/admin/keys", get(admin::list_all_keys))
        .route("/admin/threats", get(admin::list_threats))
        .route("/admin/payments", get(admin::list_payments))
        .route("/admin/payments/:id", delete(admin::delete_payment))

        // Admin Downloads
        .route("/admin/downloads", get(admin::list_downloads).post(admin::create_download))
        .route("/admin/downloads/:id", put(admin::update_download).delete(admin::delete_download))
        .route("/admin/downloads/:id/toggle", put(admin::toggle_download))

        // Admin Settings
        .route("/admin/settings", get(admin::get_settings).put(admin::update_settings))

        // Admin Plans
        .route("/admin/plans", get(admin::list_plans).post(admin::create_plan))
        .route("/admin/plans/:id", put(admin::update_plan).delete(admin::delete_plan))
        .route("/admin/plans/:id/toggle", put(admin::toggle_plan))

        // Admin Legal
        .route("/admin/legal", get(admin::list_legal).post(admin::upsert_legal))

        // External Protection API
        .route("/v1/inspect", post(protect::inspect_traffic))

        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}