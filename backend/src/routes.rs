use std::sync::Arc;
use axum::{extract::State, http::StatusCode, routing::{any, get, post}, Json, Router};
use serde_json::{json, Value};
use crate::{auth::{self, AuthUser}, state::AppState, websocket};

// Builds HTTP/Websocket endpoints
pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/ws", any(websocket::ws_handler))
        .route("/auth/google", post(auth::google_login))
        .route("/auth/me", get(me))
        .with_state(state)
}

// GET /auth/me : returns the logged-in user's ID, 401 without a valid session token
async fn me(user: AuthUser) -> Json<Value> {
    Json(json!({ "user_id": user.id }))
}

// GET /health : returns 200 if the database answers, 503 if it doesn't
async fn health(State(state): State<Arc<AppState>>) -> StatusCode {
    match sqlx::query("SELECT 1").execute(&state.database).await {
        Ok(_) => StatusCode::OK,
        Err(e) => {
            tracing::error!(error = %e, "health check: database unreachable");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}