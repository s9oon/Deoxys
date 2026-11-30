use gpui::*;

/// The bar at the bottom of the chat where you type a message.
pub struct Composer {
    text: String,
    focus_handle: FocusHandle,
}

impl Composer {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            text: String::new(),
            focus_handle: cx.focus_handle(),
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;

        // Leave ctrl/cmd shortcuts alone (ctrl+c etc.)
        if keystroke.modifiers.control || keystroke.modifiers.platform {
            return;
        }

        match keystroke.key.as_str() {
            "backspace" => {
                self.text.pop();
            }
            "enter" => {
                // Sending comes later. For now just clear the box.
                self.text.clear();
            }
            _ => {
                if let Some(ch) = &keystroke.key_char {
                    self.text.push_str(ch);
                }
            }
        }

        cx.notify();
    }

    fn on_click(&mut self, _: &MouseDownEvent, window: &mut Window, _: &mut Context<Self>) {
        window.focus(&self.focus_handle);
    }
}

impl Render for Composer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus_handle.is_focused(window);

        let (content, color) = if self.text.is_empty() {
            ("Type a message...".to_string(), rgb(0x9ca3af))
        } else {
            (self.text.clone(), rgb(0x000000))
        };

        div()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_click))
            .w_64()
            .px_3()
            .py_2()
            .border_1()
            .border_color(if focused { rgb(0x2563eb) } else { rgb(0xd1d5db) })
            .rounded_md()
            .bg(rgb(0xffffff))
            .text_color(color)
            .child(content)
    }
}
