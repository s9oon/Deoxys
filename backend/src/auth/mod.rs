//! Login. The handler here is the only place that knows the order of steps:
//! Google profile -> users row -> session token.

mod extractor;
mod google;
mod session;

pub use extractor::AuthUser;

use std::sync::Arc;

use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};

use crate::state::AppState;

/// Body of POST /auth/google, sent by the desktop app after the user logs in
#[derive(Deserialize)]
pub struct GoogleLogin {
    /// One-time code Google gave the desktop app
    code: String,
    /// PKCE secret the desktop app generated before opening the browser
    code_verifier: String,
    /// The local address Google redirected to; must match exactly
    redirect_uri: String,
}

/// Reply to a successful login
#[derive(Serialize)]
pub struct LoginResponse {
    /// Send as "Authorization: Bearer <token>" on later requests
    token: String,
    user_id: i64,
}

// POST /auth/google : exchanges a Google login code for a Deoxys session
pub async fn google_login(
    State(state): State<Arc<AppState>>,
    Json(body): Json<GoogleLogin>,
) -> Result<Json<LoginResponse>, StatusCode> {
    // 1. Ask Google who this is. A bad or reused code ends here.
    let profile = google::fetch_user(
        &state.http,
        &state.google,
        &body.code,
        &body.code_verifier,
        &body.redirect_uri,
    )
    .await
    .map_err(|e| {
        tracing::warn!(error = %e, "google login rejected");
        StatusCode::UNAUTHORIZED
    })?;

    // 2. Create the user on first login; refresh email/name/avatar on later ones
    let user_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (google_sub, email, name, avatar_url)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (google_sub) DO UPDATE
             SET email = EXCLUDED.email,
                 name = EXCLUDED.name,
                 avatar_url = EXCLUDED.avatar_url
         RETURNING id",
    )
    .bind(&profile.sub)
    .bind(&profile.email)
    .bind(&profile.name)
    .bind(&profile.picture)
    .fetch_one(&state.database)
    .await
    .map_err(internal)?;

    // 3. Give the desktop app a session token
    let token = session::create(&state.database, user_id)
        .await
        .map_err(internal)?;

    tracing::info!(user_id, "user logged in");
    Ok(Json(LoginResponse { token, user_id }))
}

/// Logs a database error and turns it into a 500
fn internal(e: sqlx::Error) -> StatusCode {
    tracing::error!(error = %e, "login database error");
    StatusCode::INTERNAL_SERVER_ERROR
}
