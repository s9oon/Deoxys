use shared::UserProfile;

use crate::state::AppState;

/// Returns the user's profile, or None if no user has that id
pub async fn find_by_id(
    state: &AppState,
    user_id: i64,
) -> Result<Option<UserProfile>, sqlx::Error> {
    let row: Option<(i64, String, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT id, email, name, avatar_url FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_optional(&state.database)
            .await?;

    Ok(row.map(|(id, email, name, avatar_url)| UserProfile {
        id,
        email,
        name,
        avatar_url,
    }))
}
