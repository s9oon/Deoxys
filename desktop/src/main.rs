mod api;
mod auth;
mod views;

use gpui_kit::component::label::Label;
use gpui_kit::*;

use api::LoginResponse;
use views::login::{LoggedIn, LoginView};

/// Top-level view: the login screen until signed in, then the app
struct Root {
    login: Entity<LoginView>,
    /// Set once LoginView reports a successful sign-in
    session: Option<LoginResponse>,
    /// Keeps the LoggedIn subscription alive as long as Root exists
    _login_events: Subscription,
}

impl Root {
    fn new(cx: &mut Context<Self>) -> Self {
        let login = cx.new(|_| LoginView::new());
        let _login_events = cx.subscribe(&login, |root, _, LoggedIn(session), cx| {
            root.session = Some(session.clone());
            cx.notify();
        });

        Self {
            login,
            session: None,
            _login_events,
        }
    }
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        match &self.session {
            None => self.login.clone().into_any_element(),
            // Placeholder until the chat screen exists
            Some(session) => div()
                .flex()
                .size_full()
                .items_center()
                .justify_center()
                .child(Label::new(format!("Signed in as user {}", session.user_id)))
                .into_any_element(),
        }
    }
}

fn main() {
    application()
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);

            open_window(WindowOptions::default(), cx, |_, cx| cx.new(Root::new))
                .expect("Failed to open window");
        });
}
