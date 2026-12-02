//! Session tokens: create them at login, look them up on later requests.
//! Knows nothing about Google.

use sha2::{Digest, Sha256};
use sqlx::PgPool;

/// How long a login lasts before the user has to sign in again
const SESSION_DAYS: i32 = 30;

/// Makes a new random token for `user_id`, stores its hash, and returns the raw token.
/// The raw token is only ever sent to the desktop app; the database keeps the hash.
pub async fn create(database: &PgPool, user_id: i64) -> Result<String, sqlx::Error> {
    // 32 random bytes from the OS = 256 bits, unguessable
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("OS random number generator failed");
    let token = to_hex(&bytes);

    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, expires_at)
         VALUES ($1, $2, now() + make_interval(days => $3))",
    )
    .bind(hash(&token))
    .bind(user_id)
    .bind(SESSION_DAYS)
    .execute(database)
    .await?;

    Ok(token)
}

/// Returns the user ID a token belongs to, or None if it's unknown or expired
pub async fn find_user(database: &PgPool, token: &str) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar("SELECT user_id FROM sessions WHERE token_hash = $1 AND expires_at > now()")
        .bind(hash(token))
        .fetch_optional(database)
        .await
}

/// SHA-256 of the token, the form it's stored in
fn hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

/// Bytes -> lowercase hex string, so the token is safe to put in an HTTP header
fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
