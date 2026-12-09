use shared::{
    CreateRoomRequest, LoginRequest, LoginResponse, Message, Room, SendMessageRequest, UserProfile,
};

pub(crate) const BACKEND_URL: &str = env!("BACKEND_URL");

pub fn send_login(req: &LoginRequest) -> Result<LoginResponse, String> {
    ureq::post(format!("{BACKEND_URL}/auth/google"))
        .send_json(req)
        .map_err(|e| e.to_string())?
        .body_mut()
        .read_json()
        .map_err(|e| e.to_string())
}

pub enum MeError {
    /// 401/404: the token is no good (expired, revoked, or the user is gone)
    SignedOut,
    /// Anything else: server down, 5xx, bad JSON. The token may still be fine
    Other(String),
}

/// GET /me with the session token
pub fn fetch_me(token: &str) -> Result<UserProfile, MeError> {
    ureq::get(format!("{BACKEND_URL}/me"))
        .header("Authorization", format!("Bearer {token}"))
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(401 | 404) => MeError::SignedOut,
            e => MeError::Other(e.to_string()),
        })?
        .body_mut()
        .read_json()
        .map_err(|e| MeError::Other(e.to_string()))
}

/// GET /rooms/{room_id}/messages: up to 50 recent messages, newest first
pub fn fetch_messages(token: &str, room_id: i64) -> Result<Vec<Message>, MeError> {
    ureq::get(format!("{BACKEND_URL}/rooms/{room_id}/messages"))
        .header("Authorization", format!("Bearer {token}"))
        .call()
        .map_err(|e| match e {
            // Only 401 means a bad token here; 404 just means "not in that room"
            ureq::Error::StatusCode(401) => MeError::SignedOut,
            e => MeError::Other(e.to_string()),
        })?
        .body_mut()
        .read_json()
        .map_err(|e| MeError::Other(e.to_string()))
}

/// POST /rooms/{room_id}/messages: stores a message; the backend delivers it to the room over /ws
pub fn send_message(token: &str, room_id: i64, text: String) -> Result<Message, MeError> {
    ureq::post(format!("{BACKEND_URL}/rooms/{room_id}/messages"))
        .header("Authorization", format!("Bearer {token}"))
        .send_json(SendMessageRequest { text })
        .map_err(|e| match e {
            // Only 401 means a bad token here; 404 just means "not in that room"
            ureq::Error::StatusCode(401) => MeError::SignedOut,
            e => MeError::Other(e.to_string()),
        })?
        .body_mut()
        .read_json()
        .map_err(|e| MeError::Other(e.to_string()))
}

/// POST /rooms: creates a room with the caller as its first member
pub fn create_room(token: &str, name: String) -> Result<Room, MeError> {
    ureq::post(format!("{BACKEND_URL}/rooms"))
        .header("Authorization", format!("Bearer {token}"))
        .send_json(CreateRoomRequest { name })
        .map_err(|e| match e {
            ureq::Error::StatusCode(401) => MeError::SignedOut,
            e => MeError::Other(e.to_string()),
        })?
        .body_mut()
        .read_json()
        .map_err(|e| MeError::Other(e.to_string()))
}

/// GET /rooms: every room the signed-in user is a member of
pub fn fetch_rooms(token: &str) -> Result<Vec<Room>, MeError> {
    ureq::get(format!("{BACKEND_URL}/rooms"))
        .header("Authorization", format!("Bearer {token}"))
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(401) => MeError::SignedOut,
            e => MeError::Other(e.to_string()),
        })?
        .body_mut()
        .read_json()
        .map_err(|e| MeError::Other(e.to_string()))
}
