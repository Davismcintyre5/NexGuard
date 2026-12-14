use std::path::{Path, PathBuf};
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce, Key
};
use rand::RngCore;
use tracing::{info, error};

pub fn quarantine_file(file_path: &Path, vault_dir: &Path) -> Result<PathBuf, String> {
    info!("Quarantining file: {:?}", file_path);
    
    // 1. Read file
    let data = std::fs::read(file_path).map_err(|e| e.to_string())?;

    // 2. Generate encryption key (in production, store this securely in the OS Keychain)
    let key_bytes = [0u8; 32]; // Replace with actual random key
    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);

    // 3. Encrypt
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher.encrypt(nonce, data.as_ref()).map_err(|e| format!("Encryption failed: {}", e))?;

    // 4. Save to vault
    let file_name = file_path.file_name().unwrap_or_default().to_string_lossy();
    let vault_path = vault_dir.join(format!("{}.quarantine", file_name));
    std::fs::write(&vault_path, ciphertext).map_err(|e| e.to_string())?;

    // 5. Delete original
    std::fs::remove_file(file_path).map_err(|e| e.to_string())?;

    info!("File moved to quarantine: {:?}", vault_path);
    Ok(vault_path)
}