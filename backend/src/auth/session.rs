use oauth2::CsrfToken;
use sha2::{Digest, Sha256};

use crate::state::AppState;

/// Makes a random token, stores its hash, and returns the plain token (only the desktop ever sees it)
pub async fn create(state: &AppState, user_id: i64) -> Result<String, sqlx::Error> {
    // 32 random bytes, base64url: the same generator oauth2 uses for CSRF tokens
    let token = CsrfToken::new_random().secret().clone();

    sqlx::query("INSERT INTO sessions (user_id, token_hash) VALUES ($1, $2)")
        .bind(user_id)
        .bind(hash_token(&token))
        .execute(&state.database)
        .await?;

    Ok(token)
}

/// Returns the user_id for a token, or None if it's unknown or expired
pub async fn find_user(state: &AppState, token: &str) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar("SELECT user_id FROM sessions WHERE token_hash = $1 AND expires_at > now()")
        .bind(hash_token(token))
        .fetch_optional(&state.database)
        .await
}

fn hash_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}
