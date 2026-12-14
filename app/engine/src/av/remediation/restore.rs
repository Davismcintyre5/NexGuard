use std::path::Path;
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce, Key
};
use tracing::info;

pub fn restore_from_quarantine(quarantine_path: &Path, original_path: &Path) -> Result<(), String> {
    info!("Restoring file from quarantine: {:?}", quarantine_path);

    // 1. Read encrypted data
    let data = std::fs::read(quarantine_path).map_err(|e| e.to_string())?;

    // 2. Decrypt (In production, retrieve the key from OS Keychain)
    let key_bytes = [0u8; 32]; // Same mock key used during quarantine
    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);

    // The nonce is the first 12 bytes of our encrypted file
    if data.len() < 12 { return Err("Corrupt quarantine file".into()); }
    let (nonce_bytes, ciphertext) = data.split_at(12);
    let nonce = Nonce::from_slice(nonce_bytes);

    let plaintext = cipher.decrypt(nonce, ciphertext).map_err(|e| format!("Decryption failed: {}", e))?;

    // 3. Write back to original location
    std::fs::write(original_path, plaintext).map_err(|e| e.to_string())?;

    // 4. Delete from quarantine
    std::fs::remove_file(quarantine_path).map_err(|e| e.to_string())?;

    info!("File restored successfully to {:?}", original_path);
    Ok(())
}