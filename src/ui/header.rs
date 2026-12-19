use gpui::{App, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, rgb};

/// Reusable header component displaying a title and subtitle.
#[derive(IntoElement)]
pub struct Header {
    title: SharedString,
    subtitle: SharedString,
}

impl Header {
    pub fn new(title: impl Into<SharedString>, subtitle: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: subtitle.into(),
        }
    }
}

impl RenderOnce for Header {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .child(
                div()
                    .text_3xl()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child(self.title),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0xa6adc8))
                    .child(self.subtitle),
            )
    }
}
