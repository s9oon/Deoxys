pub mod db;

use std::sync::Arc;

use axum::{Json, extract::Path, extract::State, http::StatusCode};

use crate::{extractors::AuthUser, messages, state::AppState, users};
use shared::{
    CreateRoomRequest, InviteRequest, Message, Room, SendMessageRequest, ServerMsg, UserProfile,
};

/// GET /rooms: every room the caller is a member of
pub async fn list(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
) -> Result<Json<Vec<Room>>, StatusCode> {
    let rooms = db::rooms_for_user(&state, user.user_id)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "database error listing rooms");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(rooms))
}

/// GET /rooms/{room_id}/messages: the latest messages in a room, newest first
pub async fn messages(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(room_id): Path<i64>,
) -> Result<Json<Vec<Message>>, StatusCode> {
    let member = db::is_member(&state, room_id, user.user_id)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "database error checking room membership");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // 404, not 403, so outsiders can't tell whether the room exists
    if !member {
        return Err(StatusCode::NOT_FOUND);
    }

    let messages = db::latest_messages(&state, room_id).await.map_err(|e| {
        tracing::error!(error = %e, "database error loading messages");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(messages))
}

/// POST /rooms/{room_id}/messages: stores a message, then delivers it over /ws
/// to every connected member of the room, the sender included
pub async fn post_message(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(room_id): Path<i64>,
    Json(req): Json<SendMessageRequest>,
) -> Result<(StatusCode, Json<Message>), StatusCode> {
    let member = db::is_member(&state, room_id, user.user_id)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "database error checking room membership");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // 404, not 403, so outsiders can't tell whether the room exists
    if !member {
        return Err(StatusCode::NOT_FOUND);
    }

    let text = req.text.trim();
    if text.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Saved first, so members only ever receive the stored row (with its real id and created_at)
    let message = messages::db::insert_user_message(&state, room_id, user.user_id, text)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "database error saving message");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let members = db::member_ids(&state, room_id).await.map_err(|e| {
        tracing::error!(error = %e, "database error loading room members");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    state.hub.send_to(
        &members,
        &ServerMsg::Chat {
            message: message.clone(),
        },
    );

    Ok((StatusCode::CREATED, Json(message)))
}

/// POST /rooms: creates a room with the caller as its first member
pub async fn create_room(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(req): Json<CreateRoomRequest>,
) -> Result<(StatusCode, Json<Room>), StatusCode> {
    let name = req.name.trim();
    if name.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let id = db::create_room(&state, name, user.user_id)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "database error creating room");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let room = Room {
        id,
        name: name.to_string(),
    };

    Ok((StatusCode::CREATED, Json(room)))
}

/// POST /rooms/{room_id}/members: adds the user with the given id to the room.
/// Only members can invite. 201 with the new member, or 200 if they were already in the room
pub async fn invite(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(room_id): Path<i64>,
    Json(req): Json<InviteRequest>,
) -> Result<(StatusCode, Json<UserProfile>), StatusCode> {
    let member = db::is_member(&state, room_id, user.user_id)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "database error checking room membership");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // 404, not 403, so outsiders can't tell whether the room exists
    if !member {
        return Err(StatusCode::NOT_FOUND);
    }

    let invitee = users::db::find_by_id(&state, req.user_id)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "database error looking up user");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        // Only people who have signed in at least once have a user row
        .ok_or(StatusCode::NOT_FOUND)?;

    let added = db::add_member(&state, room_id, invitee.id)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "database error adding room member");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let status = if added {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(invitee)))
}
