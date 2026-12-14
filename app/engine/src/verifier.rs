use ed25519_dalek::{Signature, VerifyingKey};
use nexguard_core::models::feed::FeedManifest;

// In production, this public key is baked into the binary at compile time.
// It corresponds to the SIGNING_PUBLIC_KEY_PATH on your cloud server.
const CLOUD_PUBLIC_KEY_HEX: &str = "YOUR_SERVER_ED25519_PUBLIC_KEY_HEX_HERE";

pub fn verify_feed_manifest(manifest: &FeedManifest) -> bool {
    // 1. Reconstruct the verifying key
    let key_bytes = match hex::decode(CLOUD_PUBLIC_KEY_HEX) {
        Ok(b) => b,
        Err(_) => return false,
    };
    
    let key_array: [u8; 32] = match key_bytes.try_into() {
        Ok(arr) => arr,
        Err(_) => return false,
    };
    
    let verifying_key = match VerifyingKey::from_bytes(&key_array) {
        Ok(k) => k,
        Err(_) => return false,
    };

    // 2. The payload the server signed is the manifest without the signature field
    // Note: FeedManifest now derives Clone, so this clones the struct, not the reference.
    let mut manifest_clone = manifest.clone();
    manifest_clone.signature = String::new();
    
    let payload = match serde_json::to_vec(&manifest_clone) {
        Ok(p) => p,
        Err(_) => return false,
    };

    // 3. Verify the signature
    let sig_bytes = match hex::decode(&manifest.signature) {
        Ok(b) => b,
        Err(_) => return false,
    };
    
    let signature = match Signature::from_slice(&sig_bytes) {
        Ok(s) => s,
        Err(_) => return false,
    };

    verifying_key.verify_strict(&payload, &signature).is_ok()
}