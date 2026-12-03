use shared::{LoginRequest, LoginResponse};

const BACKEND_URL: &str = env!("BACKEND_URL");

pub fn send_login(req: &LoginRequest) -> Result<LoginResponse, String> {
    ureq::post(format!("{BACKEND_URL}/auth/google"))
        .send_json(req)
        .map_err(|e| e.to_string())?
        .body_mut()
        .read_json()
        .map_err(|e| e.to_string())
}
