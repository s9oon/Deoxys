use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::{StatusCode, header::AUTHORIZATION},
    middleware::Next,
    response::Response,
};

use super::session;
use crate::{extractors::AuthUser, state::AppState};

/// Guards every route it's layered on: 401 unless the request carries a valid session token.
/// On success, attaches an AuthUser to the request for handlers to extract.
pub async fn require_auth(
    State(state): State<Arc<AppState>>,
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // "Authorization: Bearer <token>" → "<token>"
    let token = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let user_id = session::find_user(&state, token)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "database error during session lookup");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    req.extensions_mut().insert(AuthUser { user_id });
    Ok(next.run(req).await)
}
