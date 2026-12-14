use axum::http::{HeaderValue, Method};
use tower_http::cors::CorsLayer;
use crate::config::Config;

pub fn build_cors(config: &Config) -> CorsLayer {
    let mut origins = vec![];

    for url in config.cors_origins.split(',') {
        if let Ok(origin) = url.trim().parse::<HeaderValue>() {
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