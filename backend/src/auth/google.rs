use oauth2::basic::{BasicClient, BasicTokenResponse};
use oauth2::{
    AuthorizationCode, ClientId, ClientSecret, PkceCodeVerifier, RedirectUrl, TokenResponse,
    TokenUrl,
};
use serde::Deserialize;

use crate::state::AppState;
use shared::LoginRequest;

const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const GOOGLE_USERINFO_URL: &str = "https://openidconnect.googleapis.com/v1/userinfo";

/// What Google's userinfo endpoint returns for the openid/email/profile scopes
#[derive(Deserialize)]
pub struct GoogleUser {
    /// Google's stable ID for this account
    pub sub: String,
    pub email: String,
    pub name: Option<String>,
    pub picture: Option<String>,
}

/// Trades the desktop's code + PKCE verifier for Google's tokens (uses the client secret)
pub async fn exchange_code(
    state: &AppState,
    req: LoginRequest,
) -> Result<BasicTokenResponse, Box<dyn std::error::Error>> {
    let client = BasicClient::new(ClientId::new(state.google.client_id.clone()))
        .set_client_secret(ClientSecret::new(state.google.client_secret.clone()))
        .set_token_uri(TokenUrl::new(GOOGLE_TOKEN_URL.to_string())?)
        .set_redirect_uri(RedirectUrl::new(req.redirect_uri)?);

    let token = client
        .exchange_code(AuthorizationCode::new(req.auth_code))
        .set_pkce_verifier(PkceCodeVerifier::new(req.pkce_verifier))
        .request_async(&state.http)
        .await?;

    Ok(token)
}

/// Asks Google who the access token belongs to
pub async fn fetch_user(
    state: &AppState,
    token: &BasicTokenResponse,
) -> Result<GoogleUser, Box<dyn std::error::Error>> {
    let user = state
        .http
        .get(GOOGLE_USERINFO_URL)
        .bearer_auth(token.access_token().secret())
        .send()
        .await?
        .error_for_status()?
        .json::<GoogleUser>()
        .await?;

    Ok(user)
}
