//! Talks to Google: trades a login code for the user's Google profile.
//! Knows nothing about the database or sessions.

use serde::Deserialize;

use crate::state::GoogleOAuth;

const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const USERINFO_URL: &str = "https://openidconnect.googleapis.com/v1/userinfo";

/// Reply from the token endpoint. Google sends more fields; serde ignores the rest.
#[derive(Deserialize)]
struct GoogleToken {
    access_token: String,
}

/// Reply from the userinfo endpoint
#[derive(Deserialize)]
pub struct GoogleUser {
    /// Permanent Google account ID, stored as users.google_sub
    pub sub: String,
    pub email: String,
    pub name: Option<String>,
    /// Avatar URL, stored as users.avatar_url
    pub picture: Option<String>,
}

/// Trades a one-time login code for the user's Google profile.
/// Call 1 swaps the code for an access token, call 2 uses the token to ask who the user is.
pub async fn fetch_user(
    http: &reqwest::Client,
    oauth: &GoogleOAuth,
    code: &str,
    code_verifier: &str,
    redirect_uri: &str,
) -> Result<GoogleUser, reqwest::Error> {
    // Call 1: code -> access token. Google rejects it (400) if the code, verifier
    // or redirect_uri don't match what the desktop app used.
    let token: GoogleToken = http
        .post(TOKEN_URL)
        .form(&[
            ("code", code),
            ("code_verifier", code_verifier),
            ("redirect_uri", redirect_uri),
            ("client_id", oauth.client_id.as_str()),
            ("client_secret", oauth.client_secret.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    // Call 2: access token -> profile
    http.get(USERINFO_URL)
        .bearer_auth(&token.access_token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}
