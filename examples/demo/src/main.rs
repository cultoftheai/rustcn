//! A small GPUI app showcasing `rsmarkup` markup and the `rustcn` shadcn components.

mod app;
mod sections;

use gpui::{
    App, Application, Bounds, Focusable, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions,
    prelude::*, px, size,
};

use app::Demo;

gpui::actions!(rsmarkup_demo, [ToggleTheme, ClearDone, CloseDialog, Quit]);

fn main() {
    Application::new().run(|cx: &mut App| {
        rustcn::init(cx);
        bind_keys(cx);
        cx.on_action(|_: &Quit, cx| cx.quit());
        open_window(cx);
        cx.activate(true);
    });
}

/// Binds the demo shortcuts; `secondary` is cmd on macOS and ctrl elsewhere.
fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("secondary-shift-t", ToggleTheme, Some("Demo")),
        KeyBinding::new("secondary-backspace", ClearDone, Some("Demo")),
        KeyBinding::new("escape", CloseDialog, Some("Demo")),
        KeyBinding::new("secondary-q", Quit, None),
    ]);
}

/// Opens the demo window and focuses its root view so its key context is active.
fn open_window(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1200.), px(860.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions {
            title: Some("rsmarkup demo".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    cx.open_window(options, |window, cx| {
        let demo = cx.new(|cx| Demo::new(window, cx));
        window.focus(&demo.focus_handle(cx));
        demo
    })
    .expect("failed to open the demo window");
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use rustcn::{ActiveTheme, ThemeMode};

    use super::*;

    #[gpui::test]
    fn renders_and_handles_shortcuts(cx: &mut TestAppContext) {
        cx.update(|cx| {
            rustcn::init(cx);
            bind_keys(cx);
        });
        let (demo, cx) = cx.add_window_view(Demo::new);
        cx.update(|window, cx| window.focus(&demo.focus_handle(cx)));
        cx.run_until_parked();

        cx.simulate_keystrokes("secondary-shift-t");
        assert_eq!(cx.update(|_, cx| cx.theme().mode()), ThemeMode::Dark);

        cx.simulate_keystrokes("secondary-backspace");
        let remaining = demo.read_with(cx, |demo, _| demo.todos.visible().len());
        assert_eq!(remaining, 2);
    }
}
