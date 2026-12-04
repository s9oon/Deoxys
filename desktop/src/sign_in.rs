use std::net::TcpListener;

use gpui_kit::*;

use crate::api;
use crate::auth::{google, redirect};
use crate::session_store;
use shared::LoginRequest;

/// Emitted once the backend accepts the sign-in, carrying the session token; Root switches to Home on it
pub struct SignedIn(pub String);

pub struct SignIn;

impl EventEmitter<SignedIn> for SignIn {}

impl SignIn {
    pub fn new() -> Self {
        Self
    }

    fn sign_in(&mut self, cx: &mut Context<Self>) {
        // Port 0: the OS picks a free port
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind redirect listener");
        let port = listener.local_addr().expect("listener address").port();
        let redirect_uri = format!("http://127.0.0.1:{port}");

        let (auth_url, csrf_token, pkce_verifier) = google::build_auth_url(&redirect_uri);
        cx.open_url(auth_url.as_str());

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let code = redirect::wait_for_redirect(listener, &csrf_token)?;
                    let req = LoginRequest {
                        pkce_verifier: pkce_verifier.secret().clone(),
                        auth_code: code,
                        redirect_uri,
                    };
                    api::send_login(&req)
                })
                .await;

            match result {
                Ok(resp) => {
                    session_store::save(&resp.token);
                    let _ = this.update(cx, |_, cx| cx.emit(SignedIn(resp.token)));
                }
                Err(e) => eprintln!("sign-in failed: {e}"),
            }
        })
        .detach();
    }
}

impl Render for SignIn {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let button = div()
            .id("sign-in")
            .px_8()
            .py_3()
            .bg(rgb(0x8b1520))
            .border_1()
            .border_color(rgb(0xb3202a))
            .text_color(rgb(0xecdcc8))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(0xa61c28)))
            .active(|style| style.bg(rgb(0x6e0f18)))
            .child("Sign in with Google")
            .on_click(cx.listener(|this, _, _, cx| this.sign_in(cx)));

        // Fill the window and put the button in the middle
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(button)
    }
}
