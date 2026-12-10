use axum::http::{HeaderValue, Method};
use tower_http::cors::CorsLayer;
use crate::config::Config;

pub fn build_cors(config: &Config) -> CorsLayer {
    let mut origins = vec![
        // Hardcoded fallbacks for local development to prevent CORS issues
        "http://localhost:3000".parse::<HeaderValue>().unwrap(),
        "http://localhost:3001".parse::<HeaderValue>().unwrap(),
        "http://127.0.0.1:3000".parse::<HeaderValue>().unwrap(),
        "http://127.0.0.1:3001".parse::<HeaderValue>().unwrap(),
    ];

    // Add the .env URLs just in case they differ (e.g., in production)
    if let Ok(origin) = config.client_url.parse::<HeaderValue>() {
        if !origins.contains(&origin) {
            origins.push(origin);
        }
    }
    if let Ok(origin) = config.admin_url.parse::<HeaderValue>() {
        if !origins.contains(&origin) {
            origins.push(origin);
        }
    }

    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::AUTHORIZATION,
            axum::http::header::CONTENT_TYPE,
            axum::http::header::ACCEPT,
        ])
        .allow_credentials(true)
}