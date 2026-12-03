use gpui_kit::component::label::Label;
use gpui_kit::*;

use shared::LoginResponse;

pub struct Home {
    session: LoginResponse,
}

impl Home {
    pub fn new(session: LoginResponse) -> Self {
        Self { session }
    }
}

impl Render for Home {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let user = &self.session.user;
        let display = user.name.as_deref().unwrap_or(&user.email);
        div().child(Label::new(format!("Signed in as {display}")))
    }
}
