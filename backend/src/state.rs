use sqlx::PgPool;

use crate::hub::Hub;

/// Shared state every handler can access (wrapped in Arc in main.rs)
pub struct AppState {
    /// Pool of database connections, reused across requests
    pub database: PgPool,
    /// Google OAuth client credentials (from GOOGLE_CLIENT_ID / GOOGLE_CLIENT_SECRET)
    pub google: GoogleConfig,
    /// HTTP client for calling Google, reused across requests
    pub http: reqwest::Client,
    /// Open WebSocket connections, and chat delivery through them
    pub hub: Hub,
}

pub struct GoogleConfig {
    pub client_id: String,
    pub client_secret: String,
}

impl AppState {
    /// Connects to Postgres and builds the state. Fails if the database is unreachable.
    pub async fn connect(database_url: &str, google: GoogleConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let database = PgPool::connect(database_url).await?;
        tracing::info!("connected to postgres");

        sqlx::migrate!().run(&database).await?;
        tracing::info!("migrations applied");

        // No redirects: oauth2 recommends this so a token request can't be bounced elsewhere
        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()?;

        Ok(Self { database, google, http, hub: Hub::default() })
    }
}
