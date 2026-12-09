use crate::{auth, rooms, state::AppState, users, websocket};
use axum::{
    Router,
    extract::State,
    http::StatusCode,
    middleware,
    routing::{any, get, post},
};
use std::sync::Arc;

/// Builds HTTP/Websocket endpoints
pub fn router(state: Arc<AppState>) -> Router {
    // Anyone can call these
    let public = Router::new()
        .route("/health", get(health))
        .route("/auth/google", post(auth::google_login));

    // Everything here needs "Authorization: Bearer <token>"; handlers get it as AuthUser
    let protected = Router::new()
        .route("/me", get(users::me))
        .route(
            "/rooms/{room_id}/messages",
            get(rooms::messages).post(rooms::post_message),
        )
        .route("/ws", any(websocket::ws_handler))
        .route("/rooms", get(rooms::list).post(rooms::create_room))
        .route("/rooms/{room_id}/members", post(rooms::invite))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::middleware::require_auth,
        ));

    public.merge(protected).with_state(state)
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
