use gpui::{
    App, ClickEvent, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
    rgb,
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Visual style presets for [`Button`].
#[derive(Clone, Copy)]
pub enum ButtonVariant {
    Success,
    Danger,
    Neutral,
}

/// Reusable stateless button component using GPUI's `RenderOnce` + `IntoElement` pattern.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    fixed_width: Option<f32>,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::Neutral,
            fixed_width: None,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn fixed_width(mut self, width: f32) -> Self {
        self.fixed_width = Some(width);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (bg, hover_bg, active_bg, text_color, is_large) = match self.variant {
            ButtonVariant::Success => (0xa6e3a1, 0x94e2d5, 0x40a02b, 0x11111b, true),
            ButtonVariant::Danger => (0xf38ba8, 0xeba0ac, 0xd20f39, 0x11111b, true),
            ButtonVariant::Neutral => (0x45475a, 0x585b70, 0x313244, 0xcdd6f4, false),
        };

        let mut el = div()
            .id(self.id)
            .flex()
            .justify_center()
            .items_center()
            .h(px(44.0))
            .rounded_lg()
            .bg(rgb(bg))
            .hover(move |style| style.bg(rgb(hover_bg)))
            .active(move |style| style.bg(rgb(active_bg)))
            .text_color(rgb(text_color))
            .cursor_pointer();

        el = match self.fixed_width {
            Some(width) => el.w(px(width)),
            None => el.px_5(),
        };

        el = if is_large {
            el.text_xl().font_weight(gpui::FontWeight::BOLD)
        } else {
            el.text_sm().font_weight(gpui::FontWeight::SEMIBOLD)
        };

        if let Some(handler) = self.on_click {
            el = el.on_click(move |event, window, cx| handler(event, window, cx));
        }

        el.child(self.label)
    }
}
