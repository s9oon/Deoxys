//! Every HTTP call from the desktop app to the Deoxys backend.

use serde::{Deserialize, Serialize};

/// Backend address, baked in at build time; defaults to a local `cargo run` backend
const BACKEND_URL: &str = match option_env!("DEOXYS_BACKEND_URL") {
    Some(url) => url,
    None => "http://localhost:3000",
};

/// Body of POST /auth/google. Must match the backend's struct field-for-field.
#[derive(Serialize)]
pub struct GoogleLogin {
    pub code: String,
    pub code_verifier: String,
    pub redirect_uri: String,
}

/// Reply to a successful login
#[derive(Deserialize, Clone)]
pub struct LoginResponse {
    /// Send as "Authorization: Bearer <token>" on later requests
    pub token: String,
    pub user_id: i64,
}

/// POST /auth/google : trades a Google login code for a Deoxys session. Blocking.
pub fn google_login(body: &GoogleLogin) -> Result<LoginResponse, ureq::Error> {
    ureq::post(format!("{BACKEND_URL}/auth/google"))
        .send_json(body)?
        .body_mut()
        .read_json()
}
