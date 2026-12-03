mod api;
mod auth;
mod home;
mod sign_in;

use gpui_kit::*;

use home::Home;
use sign_in::SignIn;

enum Page {
    SignIn(Entity<SignIn>),
    Home(Entity<Home>),
}

struct Root {
    page: Page,
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        match &self.page {
            Page::SignIn(view) => div().child(view.clone()),
            Page::Home(view) => div().child(view.clone()),
        }
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

        open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|cx| Root {
                page: Page::SignIn(cx.new(|_| SignIn::new())),
            })
        })
        .expect("Failed to open window");
    });
}
