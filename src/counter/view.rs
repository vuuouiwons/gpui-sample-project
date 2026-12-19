use gpui::{ClickEvent, Context, Render, Window, div, prelude::*, rgb};

use crate::ui::{Button, ButtonVariant, CounterDisplay, Header};

use super::service::CounterService;

/// Stateful GPUI view for the counter domain.
///
/// Composes stateless UI components from `crate::ui`, receives user actions
/// (button clicks), and delegates business logic to [`CounterService`].
pub struct CounterView {
    service: CounterService,
}

impl CounterView {
    pub fn new(service: CounterService) -> Self {
        Self { service }
    }

    fn on_increment(&mut self, _event: &ClickEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.service.increment();
        cx.notify();
    }

    fn on_decrement(&mut self, _event: &ClickEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.service.decrement();
        cx.notify();
    }

    fn on_reset(&mut self, _event: &ClickEvent, _window: &mut Window, cx: &mut Context<Self>) {
        self.service.reset();
        cx.notify();
    }
}

impl Render for CounterView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .justify_center()
            .items_center()
            .gap_6()
            .child(Header::new("Hello, World!", "GPUI Counter Sample"))
            .child(CounterDisplay::new(self.service.current_count()))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_4()
                    .child(
                        Button::new("decrement-btn", "-")
                            .variant(ButtonVariant::Danger)
                            .fixed_width(56.0)
                            .on_click(cx.listener(Self::on_decrement)),
                    )
                    .child(
                        Button::new("reset-btn", "Reset")
                            .variant(ButtonVariant::Neutral)
                            .on_click(cx.listener(Self::on_reset)),
                    )
                    .child(
                        Button::new("increment-btn", "+")
                            .variant(ButtonVariant::Success)
                            .fixed_width(56.0)
                            .on_click(cx.listener(Self::on_increment)),
                    ),
            )
    }
}
