mod api;
mod auth;
mod home;
mod session_store;
mod side_panel;
mod sign_in;

use gpui_kit::component::{Root, Theme, TitleBar};
use gpui_kit::*;

use home::{Home, SignedOut};
use sign_in::{SignIn, SignedIn};

enum Page {
    SignIn(Entity<SignIn>),
    Home(Entity<Home>),
}

/// Top-level view: title bar plus the current page. gpui-kit's `Root` wraps it so dialogs can open
struct Shell {
    page: Page,
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Our own title bar replaces the white Windows one, so it can be any colour
        let title_bar = TitleBar::new()
            .bg(rgb(0x000000))
            .border_b_0()
            .child("Deoxys");

        let content = match &self.page {
            Page::SignIn(view) => div().flex_1().child(view.clone()),
            Page::Home(view) => div().flex_1().child(view.clone()),
        };

        // Dark blood red behind every page
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x2a0505))
            .text_color(rgb(0xecdcc8))
            .child(title_bar)
            .child(content)
    }
}

/// Builds Home and switches to SignIn if it reports the token is no good
fn home_page(token: String, cx: &mut Context<Shell>) -> Page {
    let home = cx.new(|cx| Home::new(token, cx));

    cx.subscribe(&home, |shell: &mut Shell, _, _: &SignedOut, cx| {
        shell.page = sign_in_page(cx);
        cx.notify();
    })
    .detach();

    Page::Home(home)
}

/// Builds SignIn and switches to Home once sign-in succeeds
fn sign_in_page(cx: &mut Context<Shell>) -> Page {
    let sign_in = cx.new(|_| SignIn::new());

    cx.subscribe(&sign_in, |shell: &mut Shell, _, event: &SignedIn, cx| {
        shell.page = home_page(event.0.clone(), cx);
        cx.notify();
    })
    .detach();

    Page::SignIn(sign_in)
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        // KeyBinding::new parses without knowing the OS, so "secondary-k" is rejected; spell out ctrl
        cx.bind_keys([KeyBinding::new("ctrl-k", side_panel::FindRoom, None)]);

        // The title bar's minimise/maximise/close icons use the theme's foreground,
        // which is dark by default and vanishes on red
        Theme::update(cx, |theme| {
            theme.colors.foreground = rgb(0xecdcc8).into();
            theme.colors.secondary_hover = rgb(0x4a0c0c).into();
            theme.colors.secondary_active = rgb(0x5c1010).into();
        });

        let bounds = Bounds::centered(None, size(px(960.), px(640.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            // Hides the system title bar; Shell draws a TitleBar instead
            ..TitleBar::window_options()
        };

        open_window(options, cx, |window, cx| {
            let shell = cx.new(|cx| {
                let page = match session_store::load() {
                    Some(token) => home_page(token, cx),
                    None => sign_in_page(cx),
                };
                Shell { page }
            });
            // Root hosts the dialog layer on top of Shell
            cx.new(|cx| Root::new(shell, window, cx))
        })
        .expect("Failed to open window");
    });
}
