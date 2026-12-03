use std::net::TcpListener;

use gpui_kit::component::{
    button::{Button, ButtonVariants},
    label::Label,
};
use gpui_kit::*;

use crate::api;
use crate::auth::{google, redirect};
use shared::{LoginRequest, LoginResponse};

pub struct SignIn {
    session: Option<LoginResponse>,
}

impl SignIn {
    pub fn new() -> Self {
        Self { session: None }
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

impl Render for SignIn {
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
