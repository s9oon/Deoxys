use gpui_kit::component::label::Label;
use gpui_kit::*;

use shared::UserProfile;

use crate::api::{self, MeError};
use crate::session_store;

/// Emitted when /me says the token is no good; Root switches to SignIn on it
pub struct SignedOut;

/// Where loading the signed-in user's profile is at
enum Profile {
    /// Waiting for /me
    Loading,
    Loaded(UserProfile),
    /// /me failed for a reason other than a bad token (e.g. server down)
    Failed(String),
}

pub struct Home {
    profile: Profile,
}

impl EventEmitter<SignedOut> for Home {}

impl Home {
    /// Opens with "Loading…" and asks the backend who the token belongs to
    pub fn new(token: String, cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { api::fetch_me(&token) }).await;

            let _ = this.update(cx, |home, cx| {
                match result {
                    Ok(user) => home.profile = Profile::Loaded(user),
                    Err(MeError::SignedOut) => {
                        session_store::clear();
                        cx.emit(SignedOut);
                        return;
                    }
                    Err(MeError::Other(e)) => {
                        eprintln!("loading profile failed: {e}");
                        home.profile = Profile::Failed("Can't reach the server".to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();

        Self { profile: Profile::Loading }
    }
}

impl Render for Home {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let text = match &self.profile {
            Profile::Loading => "Loading…".to_string(),
            Profile::Loaded(user) => {
                let display = user.name.as_deref().unwrap_or(&user.email);
                format!("Signed in as {display}")
            }
            Profile::Failed(error) => error.clone(),
        };
        div().child(Label::new(text))
    }
}
