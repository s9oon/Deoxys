//! AuthUser: an axum extractor for routes that need a logged-in user.
//! Add `user: AuthUser` to a handler's arguments and axum rejects the request
//! with 401 before the handler runs if the token is missing, unknown or expired.

use std::sync::Arc;

use axum::{
    extract::FromRequestParts,
    http::{StatusCode, header::AUTHORIZATION, request::Parts},
};

use super::session;
use crate::state::AppState;

/// The logged-in user making the request
pub struct AuthUser {
    /// users.id
    pub id: i64,
}

impl FromRequestParts<Arc<AppState>> for AuthUser {
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        // Expect "Authorization: Bearer <token>"
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or(StatusCode::UNAUTHORIZED)?;

        match session::find_user(&state.database, token).await {
            Ok(Some(id)) => Ok(AuthUser { id }),
            Ok(None) => Err(StatusCode::UNAUTHORIZED),
            Err(e) => {
                tracing::error!(error = %e, "session lookup failed");
                Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
    }
}
