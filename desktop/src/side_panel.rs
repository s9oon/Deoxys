use gpui_kit::component::avatar::Avatar;
use gpui_kit::*;

/// Silver strip down the left of Home. Its own view so it can grow (or become an overlay) on its own
pub struct SidePanel;

impl SidePanel {
    pub fn new() -> Self {
        Self
    }
}

impl Render for SidePanel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // No src yet, so Avatar shows its default person icon.
        // Clicking it will open the profile page later
        let profile = div()
            .id("profile")
            .cursor_pointer()
            .child(Avatar::new());

        div()
            .h_full()
            .w(px(192.))
            .flex()
            .flex_col()
            .items_start()
            .pt_3()
            .pl_3()
            .bg(rgb(0x1c0304))
            .border_r_1()
            .border_color(rgb(0x4a0c12))
            .child(profile)
    }
}
