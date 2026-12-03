mod db;

use std::sync::Arc;

use axum::{Json, Router, extract::State, http::StatusCode, routing::get};

use crate::{extractors::AuthUser, state::AppState};
use shared::UserProfile;

/// Routes under /me (protected: mounted behind require_auth)
pub fn router() -> Router<Arc<AppState>> {
    Router::new().route("/", get(me))
}

/// GET /me: the signed-in user's profile
async fn me(State(state): State<Arc<AppState>>, user: AuthUser) -> Result<Json<UserProfile>, StatusCode> {
    db::find_by_id(&state, user.user_id)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "database error loading profile");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .map(Json)
        // Valid session but the user row is gone (deleted)
        .ok_or(StatusCode::NOT_FOUND)
}
