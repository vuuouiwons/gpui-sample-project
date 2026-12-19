mod counter;
mod ui;

use gpui::{
    App, Bounds, QuitMode, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size,
};

use counter::service::CounterService;
use counter::view::CounterView;

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(420.0), px(320.0)), cx);
            let opening = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Hello World - GPUI Counter".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |_window, cx| {
                    let service = CounterService::new();
                    cx.new(|_cx| CounterView::new(service))
                },
            );

            cx.spawn(async move |cx| {
                if let Err(err) = opening.await {
                    eprintln!("Failed to open window: {err:?}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();

            cx.activate(true);
        });
}
