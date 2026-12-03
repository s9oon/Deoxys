mod api;
mod auth;
mod login;

use gpui_kit::*;

use login::Login;

struct Root {
    login: Entity<Login>,
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(self.login.clone())
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

        open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(|cx| Root {
                login: cx.new(|_| Login::new()),
            })
        })
        .expect("Failed to open window");
    });
}
