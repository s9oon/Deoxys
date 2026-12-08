use crate::api::BACKEND_URL;
use async_tungstenite::WebSocketStream;
use async_tungstenite::smol::{ConnectStream, connect_async};
use async_tungstenite::tungstenite::Message;
use async_tungstenite::tungstenite::client::IntoClientRequest;
use shared::ClientMsg;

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
    ws: &mut WebSocketStream<ConnectStream>,
) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string(msg)?;
    ws.send(Message::text(json)).await?;

    Ok(())
}
