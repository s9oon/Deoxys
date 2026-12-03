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
        div().child(Label::new(format!("Logged in as {}", self.session.user_id)))
    }
}
