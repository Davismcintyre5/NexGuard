use rand::rngs::OsRng;
use x25519_dalek::{PublicKey, StaticSecret};
use tracing::info;

pub struct WireGuardKeys {
    pub private_key: StaticSecret,
    pub public_key: PublicKey,
}

impl WireGuardKeys {
    /// Generates a new random keypair for this device.
    pub fn generate() -> Self {
        let private_key = StaticSecret::random_from_rng(OsRng);
        let public_key = PublicKey::from(&private_key);
        
        info!("Generated new WireGuard Keypair.");
        
        Self {
            private_key,
            public_key,
        }
    }

    /// Returns the Base64 encoded public key (to send to the VPN server).
    pub fn public_key_base64(&self) -> String {
        use base64::{engine::general_purpose::STANDARD, Engine as _};
        STANDARD.encode(self.public_key.as_bytes())
    }
}