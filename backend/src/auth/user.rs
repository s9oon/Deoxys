use crate::state::AppState;

use super::google::GoogleUser;

/// Creates the user on first login, refreshes their profile on later ones. Returns users.id
pub async fn upsert(state: &AppState, google: &GoogleUser) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO users (google_sub, email, name, avatar_url)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (google_sub) DO UPDATE
         SET email = EXCLUDED.email, name = EXCLUDED.name, avatar_url = EXCLUDED.avatar_url
         RETURNING id",
    )
    .bind(&google.sub)
    .bind(&google.email)
    .bind(&google.name)
    .bind(&google.picture)
    .fetch_one(&state.database)
    .await
}
