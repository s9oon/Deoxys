//! Login screen: a Sign in with Google button and a status line.
//! Emits `LoggedIn` on success; knows nothing about what happens next.

use gpui_kit::component::{
    button::{Button, ButtonVariants},
    label::Label,
};
use gpui_kit::*;

use crate::api::LoginResponse;
use crate::auth;

/// Emitted once the backend has issued a session
pub struct LoggedIn(pub LoginResponse);

pub struct LoginView {
    /// Shown under the button: progress or the last error
    status: SharedString,
    /// True while a sign-in is in progress, so a second click doesn't start another
    busy: bool,
}

impl EventEmitter<LoggedIn> for LoginView {}

impl LoginView {
    pub fn new() -> Self {
        Self {
            status: "".into(),
            busy: false,
        }
    }

    fn sign_in(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }

        // UI thread: PKCE, port, URL, then open the browser
        let pending = match auth::start() {
            Ok(pending) => pending,
            Err(e) => {
                self.status = format!("Can't start sign-in: {e}").into();
                cx.notify();
                return;
            }
        };
        cx.open_url(&pending.url);

        self.busy = true;
        self.status = "Waiting for you to sign in in the browser…".into();
        cx.notify();

        // Background: wait for the redirect and talk to the backend, then report back here
        cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async move { auth::finish(pending) }).await;

            this.update(cx, |view, cx| {
                view.busy = false;
                match result {
                    Ok(session) => {
                        view.status = "Signed in".into();
                        cx.emit(LoggedIn(session));
                    }
                    Err(e) => view.status = format!("Sign-in failed: {e}").into(),
                }
                cx.notify();
            })
            .ok(); // view already closed; nothing to update
        })
        .detach();
    }
}

impl Render for LoginView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child(Label::new("Deoxys"))
            .child(
                Button::new("sign-in")
                    .primary()
                    .label("Sign in with Google")
                    .loading(self.busy)
                    .on_click(cx.listener(|view, _, _, cx| view.sign_in(cx))),
            )
            .child(Label::new(self.status.clone()))
    }
}
