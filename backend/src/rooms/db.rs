use shared::{Message, Room};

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

/// Every room the user is a member of, oldest first
pub async fn rooms_for_user(state: &AppState, user_id: i64) -> Result<Vec<Room>, sqlx::Error> {
    let rows: Vec<(i64, String)> = sqlx::query_as(
        "SELECT r.id, r.name
         FROM rooms r
         JOIN room_members m ON m.room_id = r.id
         WHERE m.user_id = $1
         ORDER BY r.created_at",
    )
    .bind(user_id)
    .fetch_all(&state.database)
    .await?;

    Ok(rows.into_iter().map(|(id, name)| Room { id, name }).collect())
}

/// Ids of every member of the room
pub async fn member_ids(state: &AppState, room_id: i64) -> Result<Vec<i64>, sqlx::Error> {
    sqlx::query_scalar("SELECT user_id FROM room_members WHERE room_id = $1")
        .bind(room_id)
        .fetch_all(&state.database)
        .await
}

/// Adds the user to the room's members. Returns false if they were already a member
pub async fn add_member(state: &AppState, room_id: i64, user_id: i64) -> Result<bool, sqlx::Error> {
    // (room_id, user_id) is the primary key, so an existing member is left as is
    let result = sqlx::query(
        "INSERT INTO room_members (room_id, user_id) VALUES ($1, $2)
         ON CONFLICT (room_id, user_id) DO NOTHING",
    )
    .bind(room_id)
    .bind(user_id)
    .execute(&state.database)
    .await?;

    Ok(result.rows_affected() == 1)
}

/// Creates a room and makes its creator a member, in one transaction. Returns the new room's id
pub async fn create_room(state: &AppState, name: &str, user_id: i64) -> Result<i64, sqlx::Error> {
    // An early return before commit drops tx, which rolls back: never a room without its creator
    let mut tx = state.database.begin().await?;

    let (room_id,): (i64,) =
        sqlx::query_as("INSERT INTO rooms (name, created_by) VALUES ($1, $2) RETURNING id")
            .bind(name)
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;

    sqlx::query("INSERT INTO room_members (room_id, user_id) VALUES ($1, $2)")
        .bind(room_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    Ok(room_id)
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
