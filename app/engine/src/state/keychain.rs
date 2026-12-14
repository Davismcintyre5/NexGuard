use tracing::info;
use rand::{distributions::Alphanumeric, Rng};
use keyring::Entry;

const SERVICE_NAME: &str = "NexGuardEngine";
const USER_NAME: &str = "IpcAuthToken";

/// Retrieves the IPC token from the OS Keychain.
/// If it doesn't exist, generates a new secure one and saves it.
pub async fn get_or_create_token() -> Result<String, String> {
    // Note: The 'keyring' crate is required in Cargo.toml
    let entry = Entry::new(SERVICE_NAME, USER_NAME).map_err(|e| e.to_string())?;

    match entry.get_password() {
        Ok(token) => {
            info!("IPC token loaded from OS Keychain.");
            Ok(token)
        }
        Err(keyring::Error::NoEntry) => {
            info!("No IPC token found. Generating a new one...");
            let new_token: String = rand::thread_rng()
                .sample_iter(&Alphanumeric)
                .take(64)
                .map(char::from)
                .collect();

            entry.set_password(&new_token).map_err(|e| e.to_string())?;
            info!("New IPC token saved to OS Keychain.");
            Ok(new_token)
        }
        Err(e) => Err(format!("Failed to access OS Keychain: {}", e)),
    }
}