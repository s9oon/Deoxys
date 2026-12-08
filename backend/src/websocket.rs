use axum::{
    body::Bytes,
    extract::ws::{Message, Utf8Bytes, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
};

use axum::extract::State;

use shared::ClientMsg;

use std::{net::SocketAddr, sync::Arc};

use crate::{extractors::AuthUser, rooms, state::AppState};

// Allows extracting the IP of the connecting user
use axum::extract::connect_info::ConnectInfo;
use axum::extract::ws::CloseFrame;

// Allows splitting the websocket stream into separate TX and RX branches
use futures_util::{
    sink::SinkExt,
    stream::{SplitStream, StreamExt},
};

/// GET /ws: upgrades the HTTP request to a WebSocket.
/// Returns 101 right away; `handle_socket` then runs the connection in its own task.
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> impl IntoResponse {
    // finalize the upgrade process by returning upgrade callback.
    // user_id comes from the token require_auth checked, so it's fixed for this connection.
    ws.on_upgrade(move |socket| handle_socket(socket, addr, state, user.user_id))
}

/// Actual websocket statemachine (one will be spawned per connection)
pub async fn handle_socket(mut socket: WebSocket, who: SocketAddr, state: Arc<AppState>, user_id: i64) {
    if ping_socket(&mut socket, who).await.is_err() {
        return; // can't send, nothing to salvage
    }

    let (mut sender, receiver) = socket.split();

    // The hub drops messages in this connection's inbox; the write task below sends them out
    let (connection_id, mut inbox) = state.hub.join(user_id);

    let mut write_task = tokio::spawn(async move {
        while let Some(msg) = inbox.recv().await {
            let json = serde_json::to_string(&msg).unwrap();
            if sender.send(Message::Text(json.into())).await.is_err() {
                break;
            }
        }
    });

    let read_state = state.clone();
    let mut read_task = tokio::spawn(read_loop(receiver, read_state, user_id));

    // Whichever side stops first (client left, or socket can't send) ends the other
    tokio::select! {
        _ = &mut write_task => read_task.abort(),
        _ = &mut read_task => write_task.abort(),
    }

    state.hub.leave(user_id, connection_id);
}

/// Reads client messages until the socket closes
async fn read_loop(mut receiver: SplitStream<WebSocket>, state: Arc<AppState>, user_id: i64) {
    // Loop listening for client messages
    while let Some(Ok(msg)) = receiver.next().await {
        // Only handle text, ignore other message types
        let Message::Text(text) = msg else {
            // Abort loop if connection closed
            if matches!(msg, Message::Close(_)) {
                break;
            }
            continue;
        };

        // Deserialize message
        let Ok(client_msg) = serde_json::from_str::<ClientMsg>(&text) else {
            continue;
        };

        match client_msg {
            ClientMsg::Chat { room_id, text } => {
                // room_id comes from the client, so check it; skips on DB error or not a member
                let Ok(true) = rooms::db::is_member(&state, room_id, user_id).await else {
                    continue;
                };

                // Saves it and delivers it to every connected member, this connection included
                if let Err(e) = state.hub.post_chat(&state, room_id, user_id, &text).await {
                    tracing::error!(error = %e, "database error posting chat message");
                }
            }
        }
    }
}

/// Sends a ping to check the connection is alive.
/// An error means the socket can't send anymore and should be closed.
async fn ping_socket(socket: &mut WebSocket, who: SocketAddr) -> Result<(), axum::Error> {
    match socket
        .send(Message::Ping(Bytes::from_static(&[1, 2, 3])))
        .await
    {
        Ok(()) => {
            tracing::debug!(%who, "pinged");
            Ok(())
        }
        Err(e) => {
            tracing::warn!(%who, error = %e, "could not send ping");
            Err(e)
        }
    }
}
