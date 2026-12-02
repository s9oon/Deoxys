use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

use gpui_kit::component::{
    button::{Button, ButtonVariants},
    label::Label,
};
use gpui_kit::*;
use oauth2::basic::BasicClient;
use oauth2::url::Url;
use oauth2::{AuthUrl, ClientId, CsrfToken, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope};

use shared::{LoginRequest, LoginResponse};

const CLIENT_ID: &str = env!("GOOGLE_CLIENT_ID");
const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const BACKEND_URL: &str = env!("BACKEND_URL");

pub struct Login {
    session: Option<LoginResponse>,
}

impl Login {
    pub fn new() -> Self {
        Self { session: None }
    }

    fn sign_in(&mut self, cx: &mut Context<Self>) {
        // Port 0: the OS picks a free port
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind redirect listener");
        let port = listener.local_addr().expect("listener address").port();
        let redirect_uri = format!("http://127.0.0.1:{port}");

        let (auth_url, csrf_token, pkce_verifier) = build_auth_url(&redirect_uri);
        cx.open_url(auth_url.as_str());

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let code = wait_for_redirect(listener, &csrf_token)?;
                    let req = LoginRequest {
                        pkce_verifier: pkce_verifier.secret().clone(),
                        auth_code: code,
                        redirect_uri,
                    };
                    send_login(&req)
                })
                .await;

            match result {
                Ok(resp) => {
                    let _ = this.update(cx, |this, cx| {
                        this.session = Some(resp);
                        cx.notify();
                    });
                }
                Err(e) => eprintln!("sign-in failed: {e}"),
            }
        })
        .detach();
    }
}

fn build_auth_url(redirect_uri: &str) -> (Url, CsrfToken, PkceCodeVerifier) {
    let client = BasicClient::new(ClientId::new(CLIENT_ID.to_string()))
        .set_auth_uri(AuthUrl::new(GOOGLE_AUTH_URL.to_string()).expect("valid auth URL"))
        .set_redirect_uri(RedirectUrl::new(redirect_uri.to_string()).expect("valid redirect URL"));

    let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

    let (auth_url, csrf_token) = client
        .authorize_url(CsrfToken::new_random)
        .add_scope(Scope::new("openid".to_string()))
        .add_scope(Scope::new("email".to_string()))
        .add_scope(Scope::new("profile".to_string()))
        .set_pkce_challenge(pkce_challenge)
        .url();

    (auth_url, csrf_token, pkce_verifier)
}

/// Blocks until the browser hits the redirect URI, then returns Google's `code`.
fn wait_for_redirect(listener: TcpListener, csrf_token: &CsrfToken) -> Result<String, String> {
    for stream in listener.incoming() {
        let mut stream = stream.map_err(|e| e.to_string())?;

        // Request line looks like: GET /?state=...&code=...&scope=... HTTP/1.1
        let mut request_line = String::new();
        BufReader::new(&stream)
            .read_line(&mut request_line)
            .map_err(|e| e.to_string())?;

        let Some(path) = request_line.split_whitespace().nth(1) else {
            continue;
        };
        // query_pairs() also percent-decodes (Google's codes contain '/')
        let url = Url::parse(&format!("http://127.0.0.1{path}")).map_err(|e| e.to_string())?;

        let mut code = None;
        let mut state = None;
        let mut error = None;
        for (key, value) in url.query_pairs() {
            match key.as_ref() {
                "code" => code = Some(value.into_owned()),
                "state" => state = Some(value.into_owned()),
                "error" => error = Some(value.into_owned()),
                _ => {}
            }
        }

        // e.g. the browser asking for /favicon.ico
        if code.is_none() && error.is_none() {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
            continue;
        }

        let body = "You can close this tab and go back to Deoxys.";
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );

        if let Some(error) = error {
            return Err(format!("Google returned an error: {error}"));
        }
        if state.as_deref() != Some(csrf_token.secret().as_str()) {
            return Err("state does not match CSRF token".to_string());
        }
        return code.ok_or_else(|| "no code in redirect".to_string());
    }

    Err("redirect listener closed".to_string())
}

fn send_login(req: &LoginRequest) -> Result<LoginResponse, String> {
    ureq::post(format!("{BACKEND_URL}/auth/google"))
        .send_json(req)
        .map_err(|e| e.to_string())?
        .body_mut()
        .read_json()
        .map_err(|e| e.to_string())
}

impl Render for Login {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match &self.session {
            None => div().child(
                Button::new("sign-in")
                    .primary()
                    .label("Sign in with Google")
                    .on_click(cx.listener(|this, _, _, cx| this.sign_in(cx))),
            ),
            Some(resp) => div().child(Label::new(format!("Logged in as {}", resp.user_id))),
        }
    }
}
