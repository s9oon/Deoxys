mod api;
mod auth;
mod sign_in;

use gpui_kit::*;

use sign_in::SignIn;

struct Root {
    sign_in: Entity<SignIn>,
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(self.sign_in.clone())
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

        open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|cx| Root {
                sign_in: cx.new(|_| SignIn::new()),
            })
        })
        .expect("Failed to open window");
    });
}
