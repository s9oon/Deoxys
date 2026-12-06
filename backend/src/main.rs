//imports
mod auth;
mod extractors;
mod routes;
mod hub;
mod messages;
mod rooms;
mod state;
mod users;
mod websocket;

use std::{net::SocketAddr, sync::Arc};
use state::{AppState, GoogleConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Logging
    tracing_subscriber::fmt().with_env_filter(
        tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
    ).init();

    // Read config from env at startup
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let database_url = std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL not set")?;
    let google = GoogleConfig {
        client_id: std::env::var("GOOGLE_CLIENT_ID").map_err(|_| "GOOGLE_CLIENT_ID not set")?,
        client_secret: std::env::var("GOOGLE_CLIENT_SECRET").map_err(|_| "GOOGLE_CLIENT_SECRET not set")?,
    };

    // Connect to the database and build the shared app state
    let state = AppState::connect(&database_url, google).await.inspect_err(|e| {
        tracing::error!(error = %e, "failed to connect to postgres");
    })?;
    let state = Arc::new(state);

    // Declare routes/endpoints
    let app = routes::router(state);

    // Listen on all interfaces so it's reachable inside a container
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    // with_connect_info lets handlers extract the client's address (ConnectInfo<SocketAddr>)
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await?;
    Ok(())
}
