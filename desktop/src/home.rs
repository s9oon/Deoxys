use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::label::Label;
use gpui_kit::*;

use crate::api::{self, MeError};
use crate::session_store;
use crate::side_panel::{FindRoom, SidePanel};

/// Emitted when /me says the token is no good; Shell switches to SignIn on it
pub struct SignedOut;

/// Where loading the signed-in user's profile is at
enum Profile {
    /// Waiting for /me
    Loading,
    /// Token is good. The profile itself isn't shown anywhere yet, so it isn't kept
    Loaded,
    /// /me failed for a reason other than a bad token (e.g. server down)
    Failed(String),
}

pub struct Home {
    profile: Profile,
    side_panel: Entity<SidePanel>,
    /// Created on first render, because InputState needs a Window and new() doesn't get one
    message_input: Option<Entity<InputState>>,
}

impl EventEmitter<SignedOut> for Home {}

impl Home {
    /// Opens with "Loading…" and asks the backend who the token belongs to
    pub fn new(token: String, cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { api::fetch_me(&token) })
                .await;

            let _ = this.update(cx, |home, cx| {
                match result {
                    Ok(_) => home.profile = Profile::Loaded,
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

        Self {
            profile: Profile::Loading,
            side_panel: cx.new(|_| SidePanel::new()),
            message_input: None,
        }
    }
}

impl Render for Home {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let message_input = self
            .message_input
            .get_or_insert_with(|| {
                cx.new(|cx| InputState::new(window, cx).placeholder("Type a message…"))
            })
            .clone();

        // Only say something when /me failed; otherwise the area stays empty
        let error = match &self.profile {
            Profile::Failed(error) => Some(Label::new(error.clone())),
            Profile::Loading | Profile::Loaded => None,
        };

        // White text bar along the bottom of the red area only, never under the panel
        let text_bar = div().p_3().child(
            Input::new(&message_input)
                .bordered(false)
                .bg(rgb(0x1c0304))
                .text_color(rgb(0xecdcc8)),
        );

        let main = div()
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .child(div().flex_1().p_3().children(error))
            .child(text_bar);

        div()
            .size_full()
            .flex()
            .flex_row()
            // Ctrl+K from anywhere in Home, e.g. while typing a message
            .on_action(cx.listener(|this, _: &FindRoom, window, cx| {
                this.side_panel
                    .update(cx, |panel, cx| panel.open_search_dialog(window, cx));
            }))
            .child(self.side_panel.clone())
            .child(main)
    }
}
