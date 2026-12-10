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
            port: env::var("APP_PORT").unwrap_or_else(|_| "5000".into()).parse().unwrap(),
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            redis_url: env::var("REDIS_URL").expect("REDIS_URL must be set"),
            client_url: env::var("CLIENT_URL").unwrap_or_else(|_| "http://localhost:3000".into()),
            admin_url: env::var("ADMIN_URL").unwrap_or_else(|_| "http://localhost:3001".into()),
            jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
        }
    }
}