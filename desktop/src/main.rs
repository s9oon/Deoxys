mod api;
mod auth;
mod home;
mod session_store;
mod sign_in;

use gpui_kit::*;

use home::{Home, SignedOut};
use sign_in::{SignIn, SignedIn};

enum Page {
    SignIn(Entity<SignIn>),
    Home(Entity<Home>),
}

struct Root {
    page: Page,
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Dark blood red behind every page
        let root = div().size_full().bg(rgb(0x2a0505)).text_color(rgb(0xf2e6e6));

        match &self.page {
            Page::SignIn(view) => root.child(view.clone()),
            Page::Home(view) => root.child(view.clone()),
        }
    }
}

/// Builds Home and switches to SignIn if it reports the token is no good
fn home_page(token: String, cx: &mut Context<Root>) -> Page {
    let home = cx.new(|cx| Home::new(token, cx));

    cx.subscribe(&home, |root: &mut Root, _, _: &SignedOut, cx| {
        root.page = sign_in_page(cx);
        cx.notify();
    })
    .detach();

    Page::Home(home)
}

/// Builds SignIn and switches to Home once sign-in succeeds
fn sign_in_page(cx: &mut Context<Root>) -> Page {
    let sign_in = cx.new(|_| SignIn::new());

    cx.subscribe(&sign_in, |root: &mut Root, _, event: &SignedIn, cx| {
        root.page = home_page(event.0.clone(), cx);
        cx.notify();
    })
    .detach();

    Page::SignIn(sign_in)
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

        let bounds = Bounds::centered(None, size(px(960.), px(640.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };

        open_window(options, cx, |_, cx| {
            cx.new(|cx| {
                let page = match session_store::load() {
                    Some(token) => home_page(token, cx),
                    None => sign_in_page(cx),
                };
                Root { page }
            })
        })
        .expect("Failed to open window");
    });
}
