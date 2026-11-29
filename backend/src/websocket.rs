use axum::{
    extract::ws::{Message, Utf8Bytes, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
    body::Bytes,
};

use std::{net::SocketAddr};

// Allows extracting the IP of the connecting user
use axum::extract::connect_info::ConnectInfo;
use axum::extract::ws::CloseFrame;

// Allows splitting the websocket stream into separate TX and RX branches
use futures_util::{sink::SinkExt, stream::StreamExt};

/// GET /ws: upgrades the HTTP request to a WebSocket.
/// Returns 101 right away; `handle_socket` then runs the connection in its own task.
pub async fn ws_handler(ws: WebSocketUpgrade, ConnectInfo(addr): ConnectInfo<SocketAddr>) -> impl IntoResponse {
    // finalize the upgrade process by returning upgrade callback.
    // we can customize the callback by sending additional info such as address.
    ws.on_upgrade(move |socket| handle_socket(socket, addr))
}

/// Actual websocket statemachine (one will be spawned per connection)
pub async fn handle_socket(mut socket: WebSocket, who: SocketAddr) {
    if ping_socket(&mut socket, who).await.is_err() {
        return; // can't send, nothing to salvage
    }

    // TODO: Rest of the websocket handling
}

/// Sends a ping to check the connection is alive.
/// An error means the socket can't send anymore and should be closed.
async fn ping_socket(socket: &mut WebSocket, who: SocketAddr) -> Result<(), axum::Error> {
    match socket.send(Message::Ping(Bytes::from_static(&[1, 2, 3]))).await {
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