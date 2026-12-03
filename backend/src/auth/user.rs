use shared::UserProfile;

use crate::state::AppState;

use super::google::GoogleUser;

/// Creates the user on first login, refreshes their profile on later ones. Returns their profile
pub async fn upsert(state: &AppState, google: &GoogleUser) -> Result<UserProfile, sqlx::Error> {
    let (id, email, name, avatar_url): (i64, String, Option<String>, Option<String>) = sqlx::query_as(
        "INSERT INTO users (google_sub, email, name, avatar_url)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (google_sub) DO UPDATE
         SET email = EXCLUDED.email, name = EXCLUDED.name, avatar_url = EXCLUDED.avatar_url
         RETURNING id, email, name, avatar_url",
    )
    .bind(&google.sub)
    .bind(&google.email)
    .bind(&google.name)
    .bind(&google.picture)
    .fetch_one(&state.database)
    .await?;

    Ok(UserProfile { id, email, name, avatar_url })
}
