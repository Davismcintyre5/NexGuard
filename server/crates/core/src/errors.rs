use thiserror::Error;

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Invalid input: {0}")]
    ValidationError(String),
    #[error("Cryptographic error: {0}")]
    CryptoError(String),
    #[error("Not found")]
    NotFound,
}