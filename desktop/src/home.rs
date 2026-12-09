use futures::StreamExt;
use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::label::Label;
use gpui_kit::*;

use shared::{ClientMsg, Message, ServerMsg};

use crate::api::{self, MeError};
use crate::session_store;
use crate::side_panel::{FindRoom, RoomSelected, SidePanel};
use crate::websocket;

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
    token: String,
    profile: Profile,
    /// The room picked in the side panel, if any
    room: Option<i64>,
    /// The open room's messages, oldest first
    messages: Vec<Message>,
    side_panel: Entity<SidePanel>,
    /// Created on first render, because InputState needs a Window and new() doesn't get one
    message_input: Option<Entity<InputState>>,
    /// Queue of messages for the /ws connection to send
    outgoing: UnboundedSender<ClientMsg>,
}

impl EventEmitter<SignedOut> for Home {}

impl Home {
    /// Opens with "Loading…" and asks the backend who the token belongs to
    pub fn new(token: String, cx: &mut Context<Self>) -> Self {
        let me_token = token.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { api::fetch_me(&me_token) })
                .await;

            let _ = this.update(cx, |home, cx| {
                match result {
                    Ok(_) => {
                        home.profile = Profile::Loaded;

                    }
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

        let side_panel = cx.new(|_| SidePanel::new());
        Self::load_rooms(token.clone(), cx);
        let (outgoing, outgoing_rx) = unbounded();
        Self::listen(token.clone(), outgoing_rx, cx);

        cx.subscribe(&side_panel, |home, _, event: &RoomSelected, cx| {
            home.open_room(event.0, cx)
        })
        .detach();

        Self {
            token,
            profile: Profile::Loading,
            room: None,
            messages: Vec::new(),
            side_panel,
            message_input: None,
            outgoing,
        }
    }

    /// Fills the side panel with the user's rooms once the backend answers
    fn load_rooms(token: String, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { api::fetch_rooms(&token) })
                .await;

            let _ = this.update(cx, |home, cx| match result {
                Ok(rooms) => home
                    .side_panel
                    .update(cx, |panel, cx| panel.set_rooms(rooms, cx)),
                Err(MeError::SignedOut) => {
                    session_store::clear();
                    cx.emit(SignedOut);
                }
                Err(MeError::Other(e)) => eprintln!("loading rooms failed: {e}"),
            });
        })
        .detach();
    }

    /// Opens the /ws connection, sends whatever arrives on `outgoing`,
    /// and adds each chat message for the open room as it arrives
    fn listen(token: String, mut outgoing: UnboundedReceiver<ClientMsg>, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let ws = match websocket::connect_to_websocket(&token).await {
                Ok(ws) => ws,
                Err(e) => return eprintln!("websocket connect failed: {e}"),
            };
            let (mut write, mut read) = ws.split();

            // Sending runs in its own task so it doesn't wait on the receive loop below
            cx.spawn(async move |_| {
                while let Some(msg) = outgoing.next().await {
                    if let Err(e) = websocket::send_message(&msg, &mut write).await {
                        eprintln!("websocket send failed: {e}");
                        break;
                    }
                }
            })
            .detach();

            while let Some(msg) = websocket::next_message(&mut read).await {
                let updated = this.update(cx, |home, cx| match msg {
                    ServerMsg::Chat { message } => {
                        // Messages for rooms other than the open one aren't shown
                        if home.room == Some(message.room_id) {
                            home.messages.push(message);
                            cx.notify();
                        }
                    }
                    ServerMsg::Error { message } => eprintln!("server error: {message}"),
                });
                // Home has been dropped, so nothing is left to update
                if updated.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Enter in the message box: queues the text for the open room and clears the box.
    /// The message is added to `messages` when the server delivers it back over /ws.
    fn on_message_input(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let InputEvent::PressEnter { .. } = event else {
            return;
        };
        let Some(room_id) = self.room else {
            return;
        };
        let text = input.read(cx).value().trim().to_string();
        if text.is_empty() {
            return;
        }

        // Fails only when the /ws connection has ended
        if self
            .outgoing
            .unbounded_send(ClientMsg::Chat { room_id, text })
            .is_err()
        {
            eprintln!("message not sent: not connected");
            return;
        }
        input.update(cx, |input, cx| input.set_value("", window, cx));
    }

    /// Shows the room right away (empty), then fills in its messages once the backend answers
    fn open_room(&mut self, room_id: i64, cx: &mut Context<Self>) {
        self.room = Some(room_id);
        self.messages.clear();
        cx.notify();

        let token = self.token.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { api::fetch_messages(&token, room_id) })
                .await;

            let _ = this.update(cx, |home, cx| {
                // Another room was picked while this one loaded; its answer is no longer wanted
                if home.room != Some(room_id) {
                    return;
                }
                match result {
                    Ok(mut messages) => {
                        // The backend sends newest first; the list reads top to bottom
                        messages.reverse();
                        home.messages = messages;
                    }
                    Err(MeError::SignedOut) => {
                        session_store::clear();
                        cx.emit(SignedOut);
                        return;
                    }
                    Err(MeError::Other(e)) => eprintln!("loading messages failed: {e}"),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for Home {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let message_input = self
            .message_input
            .get_or_insert_with(|| {
                let input = cx.new(|cx| InputState::new(window, cx).placeholder("Type a message…"));
                cx.subscribe_in(&input, window, Self::on_message_input)
                    .detach();
                input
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
            .child(
                div()
                    .id("messages")
                    .flex_1()
                    .overflow_y_scroll()
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(error)
                    .children(
                        self.messages
                            .iter()
                            .map(|message| div().child(message.body.clone())),
                    ),
            )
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
