use shared::Message;

use crate::state::AppState;

/// Saves a message a user wrote and returns the stored row (with its id and created_at)
pub async fn insert_user_message(
    state: &AppState,
    room_id: i64,
    user_id: i64,
    body: &str,
) -> Result<Message, sqlx::Error> {
    // sender is left out: it defaults to 'user'
    // created_at::TEXT because Message.created_at is a String and sqlx won't decode TIMESTAMPTZ into one
    let (id, room_id, sender, user_id, body, created_at): (i64, i64, String, Option<i64>, String, String) =
        sqlx::query_as(
            "INSERT INTO messages (room_id, user_id, body)
             VALUES ($1, $2, $3)
             RETURNING id, room_id, sender, user_id, body, created_at::TEXT",
        )
        .bind(room_id)
        .bind(user_id)
        .bind(body)
        .fetch_one(&state.database)
        .await?;

    Ok(Message {
        id,
        room_id,
        sender,
        user_id,
        body,
        created_at,
    })
}
