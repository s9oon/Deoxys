mod google;
pub mod middleware;
mod session;
mod user;

use std::sync::Arc;

use axum::{Json, extract::State, http::StatusCode};

use crate::state::AppState;
use shared::{LoginRequest, LoginResponse};

/// POST /auth/google: trades the desktop's code with Google, then returns a session token
pub async fn google_login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    // The desktop always redirects to its own loopback listener
    if !req.redirect_uri.starts_with("http://127.0.0.1:") {
        return Err(StatusCode::BAD_REQUEST);
    }

    let token = google::exchange_code(&state, req).await.map_err(|e| {
        tracing::warn!(error = %e, "google code exchange failed");
        StatusCode::UNAUTHORIZED
    })?;

    let google_user = google::fetch_user(&state, &token).await.map_err(|e| {
        tracing::warn!(error = %e, "google userinfo failed");
        StatusCode::UNAUTHORIZED
    })?;

    let user = user::upsert(&state, &google_user).await.map_err(database_error)?;
    let token = session::create(&state, user.id).await.map_err(database_error)?;

    tracing::info!(user_id = user.id, "signed in");
    Ok(Json(LoginResponse { token, user }))
}

fn database_error(e: sqlx::Error) -> StatusCode {
    tracing::error!(error = %e, "database error during login");
    StatusCode::INTERNAL_SERVER_ERROR
}
