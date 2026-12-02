use crate::{auth, state::AppState, websocket};
use axum::{
    Router,
    extract::State,
    http::StatusCode,
    routing::{any, get, post},
};
use std::sync::Arc;

/// Builds HTTP/Websocket endpoints
pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/ws", any(websocket::ws_handler))
        .route("/auth/google", post(auth::google_login))
        .with_state(state)
}

/// GET /health : returns 200 if the database answers, 503 if it doesn't
async fn health(State(state): State<Arc<AppState>>) -> StatusCode {
    match sqlx::query("SELECT 1").execute(&state.database).await {
        Ok(_) => StatusCode::OK,
        Err(e) => {
            tracing::error!(error = %e, "health check: database unreachable");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}
