use serde::{Deserialize, Serialize};

/// Client -> Server, during websocket connection
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
pub enum ClientMsg {
    Chat { text: String },
}

/// Server -> Client, during Websocket connection
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
pub enum ServerMsg {
    Error { message: String },
    Chat { text: String },
}

/// Desktop -> backend, POST /auth/google
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
pub struct LoginRequest {
    pub pkce_verifier: String,
    pub auth_code: String,
    pub redirect_uri: String,
}

/// Backend -> Desktop, reply to POST /auth/google
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoginResponse {
    pub token: String,
    pub user: UserProfile,
}

/// Backend -> Desktop, reply to GET /me
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserProfile {
    pub id: i64,
    pub email: String,
    pub name: Option<String>,
    pub avatar_url: Option<String>,
}
