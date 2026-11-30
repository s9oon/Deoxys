use gpui::*;

actions!(counter, [Increment]);
 
struct Counter {
    count: i32,
}
 
impl Counter {
    fn increment(&mut self, _: &Increment, _: &mut Window, cx: &mut Context<Self>) {
        self.count += 1;
        cx.notify();
    }
}
 
impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("counter")
            .flex()
            .flex_col()
            .gap_3()
            .justify_center()
            .items_center()
            .child(format!("{}", &self.count))
            .key_context("Counter")
            .on_click(cx.listener(|this, _, _, cx| {
                this.count += 1;
                cx.notify();
            }))
    }
}
 
fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.), px(500.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| Counter {
                    count: 0,
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}