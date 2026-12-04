use shared::Message;

use crate::state::AppState;

/// True if the user is a member of the room
pub async fn is_member(state: &AppState, room_id: i64, user_id: i64) -> Result<bool, sqlx::Error> {
    let row: Option<(i32,)> =
        sqlx::query_as("SELECT 1 FROM room_members WHERE room_id = $1 AND user_id = $2")
            .bind(room_id)
            .bind(user_id)
            .fetch_optional(&state.database)
            .await?;

    Ok(row.is_some())
}

/// The latest messages in a room (up to 50), newest first
pub async fn latest_messages(state: &AppState, room_id: i64) -> Result<Vec<Message>, sqlx::Error> {
    // created_at::TEXT because Message.created_at is a String and sqlx won't decode TIMESTAMPTZ into one
    let rows: Vec<(i64, i64, String, Option<i64>, String, String)> = sqlx::query_as(
        "SELECT id, room_id, sender, user_id, body, created_at::TEXT
         FROM messages
         WHERE room_id = $1
         ORDER BY created_at DESC
         LIMIT 50",
    )
    .bind(room_id)
    .fetch_all(&state.database)
    .await?;

    Ok(rows
        .into_iter()
        .map(|(id, room_id, sender, user_id, body, created_at)| Message {
            id,
            room_id,
            sender,
            user_id,
            body,
            created_at,
        })
        .collect())
}
