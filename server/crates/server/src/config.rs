use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub port: u16,
    pub database_url: String,
    pub redis_url: String,
    pub client_url: String,
    pub admin_url: String,
    pub jwt_secret: String,
}

impl Config {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();
        
        Self {
            // Render provides a PORT variable, fallback to 5000 for local
            port: env::var("PORT").unwrap_or_else(|_| "5000".into()).parse().unwrap_or(5000),
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            // Make Redis optional — fall back to a default if missing
            redis_url: env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".into()),
            client_url: env::var("CLIENT_URL").unwrap_or_else(|_| "http://localhost:3000".into()),
            admin_url: env::var("ADMIN_URL").unwrap_or_else(|_| "http://localhost:3001".into()),
            jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
        }
    }
}