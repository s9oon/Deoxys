use std::cell::Cell;

use gpui_kit::assets::IconName;
use gpui_kit::component::avatar::Avatar;
use gpui_kit::component::button::{Button, ButtonVariant, ButtonVariants as _};
use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::command::{Command, CommandItem, CommandState};
use gpui_kit::component::dialog::{DialogClose, DialogFooter};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, WindowExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use shared::{Room, UserProfile};

use crate::{api, session_store};

actions!(side_panel, [FindRoom]);

/// Emitted when a room is picked (clicked, found with search, or just created); carries its id
pub struct RoomSelected(pub i64);

/// Silver strip down the left of Home. Its own view so it can grow (or become an overlay) on its own
#[derive(Default)]
pub struct SidePanel {
    /// The user's rooms, loaded from the backend by Home. Rename and delete are still local only
    rooms: Vec<Room>,
    selected: Option<usize>,
    /// The signed-in user, from /me; None until Home has loaded it
    profile: Option<UserProfile>,
}

impl EventEmitter<RoomSelected> for SidePanel {}

impl SidePanel {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the list with the rooms Home loaded; nothing is selected yet
    pub fn set_rooms(&mut self, rooms: Vec<Room>, cx: &mut Context<Self>) {
        self.rooms = rooms;
        self.selected = None;
        cx.notify();
    }

    /// Shows the signed-in user on the avatar and in the profile dialog
    pub fn set_profile(&mut self, profile: UserProfile, cx: &mut Context<Self>) {
        self.profile = Some(profile);
        cx.notify();
    }

    fn select_room(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.selected = Some(ix);
        // Home loads the room's messages
        cx.emit(RoomSelected(self.rooms[ix].id));
        cx.notify();
    }

    fn create_room(
        &mut self,
        input: &Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = input.read(cx).value().trim().to_string();
        if name.is_empty() {
            return;
        }
        let Some(token) = session_store::load() else {
            return;
        };

        // ureq blocks, so the request runs on a background thread; the dialog stays open until it answers
        cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_spawn(async move { api::create_room(&token, name) })
                .await;

            let _ = this.update_in(cx, |this, window, cx| match result {
                Ok(room) => {
                    this.rooms.push(room);
                    this.select_room(this.rooms.len() - 1, cx);
                    window.close_dialog(cx);
                }
                // Dialog stays open so the name isn't lost
                Err(api::MeError::SignedOut) => eprintln!("creating room failed: signed out"),
                Err(api::MeError::Other(e)) => eprintln!("creating room failed: {e}"),
            });
        })
        .detach();
    }

    fn rename_room(
        &mut self,
        ix: usize,
        input: &Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = input.read(cx).value().trim().to_string();
        if name.is_empty() {
            return;
        }
        self.rooms[ix].name = name;
        window.close_dialog(cx);
        cx.notify();
    }

    fn delete_room(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.rooms.remove(ix);
        self.selected = match self.selected {
            Some(selected) if selected == ix => None,
            Some(selected) if selected > ix => Some(selected - 1),
            other => other,
        };
        // Closes both the confirm alert and the edit dialog under it
        window.close_all_dialogs(cx);
        cx.notify();
    }

    /// "+" button: a dialog with a name field. Enter or Create adds the room
    pub fn open_create_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Room name"));
        self.submit_on_enter(&input, window, cx, |this, input, window, cx| {
            this.create_room(input, window, cx)
        });

        let panel = cx.entity();
        let first_build = Cell::new(true);
        window.open_dialog(cx, move |dialog, window, cx| {
            if first_build.replace(false) {
                input.focus_handle(cx).focus(window, cx);
            }
            let (panel, create_input) = (panel.clone(), input.clone());
            let create = Button::new("create-room")
                .primary()
                .label("Create")
                .on_click(move |_, window, cx| {
                    panel.update(cx, |this, cx| this.create_room(&create_input, window, cx));
                });

            dialog.title("New room").child(Input::new(&input)).footer(
                DialogFooter::new()
                    .child(DialogClose::new().trigger(|button| button.label("Cancel")))
                    .child(create),
            )
        });
    }

    /// Search button or Ctrl+K: a palette over the room names. Enter or click selects the room
    pub fn open_search_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = cx.new(|cx| CommandState::new(window, cx));
        let panel = cx.entity();
        let first_build = Cell::new(true);
        window.open_dialog(cx, move |dialog, window, cx| {
            if first_build.replace(false) {
                state.update(cx, |state, cx| state.focus(window, cx));
            }
            let items = panel
                .read(cx)
                .rooms
                .iter()
                .map(|room| CommandItem::new().icon(IconName::Hash).label(room.name.clone()))
                .collect::<Vec<_>>();
            let panel = panel.clone();

            dialog.title("Find a room").child(
                Command::new(&state)
                    .large()
                    .bordered(false)
                    .placeholder("Search rooms…")
                    .items(items)
                    .on_confirm(move |path, window, cx| {
                        panel.update(cx, |this, cx| this.select_room(path.row, cx));
                        window.close_dialog(cx);
                    }),
            )
        });
    }

    /// Pencil button: rename the room, or delete it after a confirm
    fn open_edit_dialog(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.rooms[ix].name.clone();
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Room name")
                .default_value(name.clone())
        });
        self.submit_on_enter(&input, window, cx, move |this, input, window, cx| {
            this.rename_room(ix, input, window, cx)
        });

        let panel = cx.entity();
        let first_build = Cell::new(true);
        window.open_dialog(cx, move |dialog, window, cx| {
            if first_build.replace(false) {
                input.focus_handle(cx).focus(window, cx);
            }

            let (delete_panel, name) = (panel.clone(), name.clone());
            let delete = Button::new("delete-room")
                .danger()
                .label("Delete")
                .on_click(move |_, window, cx| {
                    let (panel, name) = (delete_panel.clone(), name.clone());
                    window.open_alert_dialog(cx, move |alert, _, _| {
                        let panel = panel.clone();
                        alert
                            .title(format!("Delete #{name}?"))
                            .description("This can't be undone.")
                            .show_cancel(true)
                            .ok_text("Delete")
                            .ok_variant(ButtonVariant::Danger)
                            .on_ok(move |_, window, cx| {
                                panel.update(cx, |this, cx| this.delete_room(ix, window, cx));
                                // delete_room already closed every dialog
                                false
                            })
                    });
                });

            let (save_panel, save_input) = (panel.clone(), input.clone());
            let save =
                Button::new("save-room")
                    .primary()
                    .label("Save")
                    .on_click(move |_, window, cx| {
                        save_panel
                            .update(cx, |this, cx| this.rename_room(ix, &save_input, window, cx));
                    });

            dialog.title("Edit room").child(Input::new(&input)).footer(
                DialogFooter::new()
                    .child(delete)
                    .child(div().flex_1())
                    .child(DialogClose::new().trigger(|button| button.label("Cancel")))
                    .child(save),
            )
        });
    }

    /// Avatar button: the signed-in user's name, email and id, with a button to copy the id
    fn open_profile_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(profile) = self.profile.clone() else {
            return;
        };

        window.open_dialog(cx, move |dialog, _, _| {
            let id = profile.id.to_string();
            let details = div()
                .flex()
                .flex_col()
                .gap_1()
                .when_some(profile.name.clone(), |details, name| {
                    details.child(div().text_lg().child(name))
                })
                .child(div().text_sm().child(profile.email.clone()))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_sm()
                        .child(format!("User id: {id}"))
                        .child(
                            Clipboard::new("copy-user-id")
                                .value(id)
                                .tooltip("Copy user id"),
                        ),
                );

            dialog.title("Profile").child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(profile_avatar(&profile).large())
                    .child(details),
            )
        });
    }

    /// Runs `submit` when Enter is pressed in `input`
    fn submit_on_enter(
        &mut self,
        input: &Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
        submit: impl Fn(&mut Self, &Entity<InputState>, &mut Window, &mut Context<Self>) + 'static,
    ) {
        cx.subscribe_in(
            input,
            window,
            move |this, input, event: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    submit(this, input, window, cx);
                }
            },
        )
        .detach();
    }

    fn render_room(&self, ix: usize, name: &str, cx: &mut Context<Self>) -> Stateful<Div> {
        let selected = self.selected == Some(ix);

        // Hidden until the row is hovered, always shown on the selected room
        let edit = Button::new(("edit-room", ix))
            .ghost()
            .xsmall()
            .icon(IconName::Pencil)
            .tooltip("Edit room")
            .on_click(cx.listener(move |this, _, window, cx| {
                // Don't let the row underneath select the room as well
                cx.stop_propagation();
                this.open_edit_dialog(ix, window, cx);
            }));
        let edit = if selected {
            div().child(edit)
        } else {
            div()
                .invisible()
                .group_hover("room", |style| style.visible())
                .child(edit)
        };

        div()
            .id(("room", ix))
            .group("room")
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .pl_2()
            .rounded_md()
            .cursor_pointer()
            .when(selected, |row| row.bg(rgb(0x5c1010)))
            .when(!selected, |row| row.hover(|style| style.bg(rgb(0x4a0c0c))))
            .child(div().flex_1().truncate().child(format!("# {name}")))
            .child(edit)
            .on_click(cx.listener(move |this, _, _, cx| this.select_room(ix, cx)))
    }
}

/// The user's picture, or their initials (or a person icon) when there isn't one
fn profile_avatar(profile: &UserProfile) -> Avatar {
    Avatar::new()
        .name(
            profile
                .name
                .clone()
                .unwrap_or_else(|| profile.email.clone()),
        )
        .when_some(profile.avatar_url.clone(), |avatar, url| avatar.src(url))
}

impl Render for SidePanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Person icon until /me has loaded; then the user's picture or initials
        let avatar = self
            .profile
            .as_ref()
            .map_or_else(Avatar::new, profile_avatar);
        let profile =
            div().w_full().flex().justify_end().child(
                div().id("profile").cursor_pointer().child(avatar).on_click(
                    cx.listener(|this, _, window, cx| this.open_profile_dialog(window, cx)),
                ),
            );

        let header = div()
            .w_full()
            .flex()
            .items_center()
            .child(div().flex_1().text_xs().child("ROOMS"))
            .child(
                Button::new("find-room")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Search)
                    .tooltip("Find a room (Ctrl+K)")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.open_search_dialog(window, cx)),
                    ),
            )
            .child(
                Button::new("new-room")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Plus)
                    .tooltip("New room")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.open_create_dialog(window, cx)),
                    ),
            );

        let rooms = self
            .rooms
            .iter()
            .enumerate()
            .map(|(ix, room)| self.render_room(ix, &room.name, cx))
            .collect::<Vec<_>>();

        div()
            .h_full()
            .w(px(192.))
            .flex()
            .flex_col()
            .items_start()
            .gap_3()
            .p_3()
            .bg(rgb(0x1c0304))
            .child(profile)
            .child(header)
            .child(div().w_full().flex().flex_col().gap_0p5().children(rooms))
    }
}
