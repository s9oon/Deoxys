use axum::{
    extract::FromRequestParts,
    http::{StatusCode, request::Parts},
};

/// The signed-in user. Only exists on routes behind `auth::middleware::require_auth`,
/// which checks the token and attaches this to the request.
#[derive(Clone)]
pub struct AuthUser {
    pub user_id: i64,
}

impl<S: Send + Sync> FromRequestParts<S> for AuthUser {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        parts.extensions.get::<AuthUser>().cloned().ok_or_else(|| {
            // Only happens if a handler asks for AuthUser on a route without require_auth
            tracing::error!("AuthUser used on a route that isn't behind require_auth");
            StatusCode::INTERNAL_SERVER_ERROR
        })
    }
}
