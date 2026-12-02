use std::sync::Arc;

use axum::{Json, extract::State, http::StatusCode};
use oauth2::basic::{BasicClient, BasicTokenResponse};
use oauth2::{AuthorizationCode, ClientId, ClientSecret, PkceCodeVerifier, RedirectUrl, TokenUrl};

use crate::state::AppState;
use shared::{LoginRequest, LoginResponse};

const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

/// POST /auth/google: trades the desktop's code with Google, then returns a session token
pub async fn google_login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    // The desktop always redirects to its own loopback listener
    if !req.redirect_uri.starts_with("http://127.0.0.1:") {
        return Err(StatusCode::BAD_REQUEST);
    }

    let _token = exchange_code(&state, req).await.map_err(|e| {
        tracing::warn!(error = %e, "google code exchange failed");
        StatusCode::UNAUTHORIZED
    })?;

    tracing::info!("google code exchanged");

    Err(StatusCode::NOT_IMPLEMENTED)
}

/// Trades the desktop's code + PKCE verifier for Google's tokens (uses the client secret)
async fn exchange_code(state: &AppState, req: LoginRequest) -> Result<BasicTokenResponse, Box<dyn std::error::Error>> {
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
