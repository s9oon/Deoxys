use serde::{Deserialize, Serialize};

/// Server -> Client, during Websocket connection
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type")]
pub enum ServerMsg {
    Error { message: String },
    /// A stored chat message, sent to every connected member of its room
    Chat { message: Message },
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

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Message {
    pub id: i64,
    pub room_id: i64,
    pub sender: String,       // "user" or "ai"
    pub user_id: Option<i64>, // None for AI messages
    pub body: String,
    pub created_at: String, // TIMESTAMPTZ sent as text (the query casts it)
}

// HTTP body for create a room
#[derive(Serialize, Deserialize, Debug)]
pub struct CreateRoomRequest {
    pub name: String,
}

/// Desktop -> backend, POST /rooms/{room_id}/messages
#[derive(Serialize, Deserialize, Debug)]
pub struct SendMessageRequest {
    pub text: String,
}

/// Desktop -> backend, POST /rooms/{room_id}/members
#[derive(Serialize, Deserialize, Debug)]
pub struct InviteRequest {
    /// Id of the user to add to the room
    pub user_id: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Room {
    pub id: i64,
    pub name: String,
}
