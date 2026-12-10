use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};

pub fn sign_payload(payload: &[u8], private_key_bytes: &[u8; 32]) -> String {
    let signing_key = SigningKey::from_bytes(private_key_bytes);
    let signature = signing_key.sign(payload);
    hex::encode(signature.to_bytes())
}

pub fn verify_signature(payload: &[u8], signature_hex: &str, public_key_bytes: &[u8; 32]) -> bool {
    let verifying_key = match VerifyingKey::from_bytes(public_key_bytes) {
        Ok(k) => k,
        Err(_) => return false,
    };
    
    let sig_bytes = match hex::decode(signature_hex) {
        Ok(b) => b,
        Err(_) => return false,
    };
    
    let signature = match Signature::from_slice(&sig_bytes) {
        Ok(s) => s,
        Err(_) => return false,
    };

    verifying_key.verify(payload, &signature).is_ok()
}