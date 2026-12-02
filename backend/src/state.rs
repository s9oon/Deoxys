use sqlx::PgPool;

/// Google OAuth client credentials, used to exchange login codes for user identity
pub struct GoogleOAuth {
    /// Identifies this app to Google
    pub client_id: String,
    /// Proves the request comes from our backend; never sent to the desktop app
    pub client_secret: String,
}

/// Shared state every handler can access (wrapped in Arc in main.rs)
pub struct AppState {
    /// Pool of database connections, reused across requests
    pub database: PgPool,
    /// Google OAuth credentials for the /auth/google login route
    pub google: GoogleOAuth,
}

impl AppState {
    /// Connects to Postgres and builds the state. Fails if the database is unreachable.
    pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
        // Should I change this to return just the PgPool?
        let database = PgPool::connect(database_url).await?;
        tracing::info!("connected to postgres");

        sqlx::migrate!().run(&database).await?;
        tracing::info!("migrations applied");

        Ok(database)
    }
}
