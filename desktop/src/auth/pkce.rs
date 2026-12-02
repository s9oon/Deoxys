//! PKCE: proves to Google that whoever finishes a login is whoever started it.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

/// 32 random bytes, base64url-encoded: 43 URL-safe characters.
/// Used for both the PKCE verifier and the `state` value.
pub fn random_string() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("OS random number generator failed");
    URL_SAFE_NO_PAD.encode(bytes)
}

/// PKCE challenge: base64url(SHA-256(verifier)), no padding.
/// Goes in the sign-in URL; the verifier itself stays in memory until the exchange.
pub fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}
