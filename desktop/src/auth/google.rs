//! Google's side of sign-in: the client ID and the sign-in page URL.

use url::Url;

/// Desktop OAuth client ID from Google Cloud Console (project deoxys-516400).
/// Safe to ship; the client secret stays on the backend.
pub const CLIENT_ID: &str = "854999717612-p8jhs3u56uuokasemi32mc7507ku08p7.apps.googleusercontent.com";

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";

/// Builds Google's sign-in page URL
pub fn sign_in_url(redirect_uri: &str, challenge: &str, state: &str) -> Url {
    Url::parse_with_params(
        AUTH_URL,
        &[
            ("client_id", CLIENT_ID),
            ("redirect_uri", redirect_uri),
            ("response_type", "code"),
            ("scope", "openid email profile"),
            ("code_challenge", challenge),
            ("code_challenge_method", "S256"),
            ("state", state),
        ],
    )
    .expect("AUTH_URL is a valid URL")
}
