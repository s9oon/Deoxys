mod chat;

use chat::Composer;
use gpui::*;

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_window, cx| {
            cx.new(Root::new)
        })
        .unwrap();

        cx.activate(true);
    });
}

/// The window's root view. Only does layout; owns the top-level views.
struct Root {
    counter: Entity<Counter>,
    composer: Entity<Composer>,
}

impl Root {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            counter: cx.new(|_cx| Counter { count: 0 }),
            composer: cx.new(Composer::new),
        }
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .justify_center()
            .items_center()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x000000))
            .child(self.counter.clone())
            .child(self.composer.clone())
    }
}

struct Counter {
    count: u32,
}

impl Counter {
    fn increment(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.count += 1;
        cx.notify();
    }

    fn render_count(&self) -> impl IntoElement {
        div()
            .text_3xl()
            .child(self.count.to_string())
    }

    fn render_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("increment")
            .px_4()
            .py_2()
            .bg(rgb(0x2563eb))
            .text_color(rgb(0xffffff))
            .cursor_pointer()
            //.hover(|style| style.bg(rgb(0x1d4ed8)))
            .child("Increment")
            .on_click(cx.listener(Self::increment))
    }
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .key_context("Counter")
            .flex()
            .flex_col()
            .gap_3()
            .items_center()
            .child(self.render_count())
            .child(self.render_button(cx))
    }
}