use crate::api::BACKEND_URL;
use async_tungstenite::smol::{ConnectStream, connect_async};
use async_tungstenite::tungstenite::Message;
use async_tungstenite::tungstenite::client::IntoClientRequest;
use async_tungstenite::{WebSocketReceiver, WebSocketSender, WebSocketStream};
use futures::StreamExt;
use shared::{ClientMsg, ServerMsg};

/// Connects to the backend's /ws endpoint
pub async fn connect_to_websocket(
    token: &str,
) -> Result<WebSocketStream<ConnectStream>, Box<dyn std::error::Error>> {
    let url = format!("{}/ws", BACKEND_URL.replacen("http", "ws", 1));

    let mut req = url.into_client_request()?;
    req.headers_mut()
        .insert("Authorization", format!("Bearer {token}").parse()?);
    let (ws_stream, _) = connect_async(req).await?;

    Ok(ws_stream)
}

pub async fn send_message(
    msg: &ClientMsg,
    ws: &mut WebSocketSender<ConnectStream>,
) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string(msg)?;
    ws.send(Message::text(json)).await?;

    Ok(())
}

/// Waits for the next ServerMsg; None once the connection is closed
pub async fn next_message(read: &mut WebSocketReceiver<ConnectStream>) -> Option<ServerMsg> {
    while let Some(Ok(frame)) = read.next().await {
        // Only text frames carry ServerMsg JSON; tungstenite answers pings itself
        let Message::Text(text) = frame else {
            continue;
        };
        // A frame that isn't a valid ServerMsg is skipped
        if let Ok(msg) = serde_json::from_str::<ServerMsg>(&text) {
            return Some(msg);
        }
    }
    None
}
