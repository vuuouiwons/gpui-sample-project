use gpui::{App, IntoElement, RenderOnce, Window, div, prelude::*, px, rgb};

/// Reusable card component that displays a numeric counter value.
#[derive(IntoElement)]
pub struct CounterDisplay {
    value: i32,
}

impl CounterDisplay {
    pub fn new(value: i32) -> Self {
        Self { value }
    }
}

impl RenderOnce for CounterDisplay {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .justify_center()
            .items_center()
            .min_w(px(160.0))
            .py_4()
            .px_8()
            .rounded_xl()
            .bg(rgb(0x313244))
            .border_1()
            .border_color(rgb(0x45475a))
            .text_3xl()
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(rgb(0x89b4fa))
            .child(format!("{}", self.value))
    }
}
