use chacha20poly1305::{
    aead::{Aead, KeyInit},
    ChaCha20Poly1305, Nonce,
};
use tracing::{error, debug};

pub struct TunnelCipher {
    cipher: ChaCha20Poly1305,
}

impl TunnelCipher {
    pub fn new(key: &[u8; 32]) -> Self {
        let cipher = ChaCha20Poly1305::new(key.into());
        Self { cipher }
    }

    pub fn encrypt(&self, nonce_bytes: [u8; 12], plaintext: &[u8]) -> Result<Vec<u8>, String> {
        let nonce = Nonce::from_slice(&nonce_bytes);
        match self.cipher.encrypt(nonce, plaintext) {
            Ok(ciphertext) => Ok(ciphertext),
            Err(e) => {
                error!("Encryption failed: {:?}", e);
                Err("Encryption failed".into())
            }
        }
    }

    pub fn decrypt(&self, nonce_bytes: [u8; 12], ciphertext: &[u8]) -> Result<Vec<u8>, String> {
        let nonce = Nonce::from_slice(&nonce_bytes);
        match self.cipher.decrypt(nonce, ciphertext) {
            Ok(plaintext) => Ok(plaintext),
            Err(e) => {
                error!("Decryption failed: {:?}", e);
                Err("Decryption failed".into())
            }
        }
    }
}