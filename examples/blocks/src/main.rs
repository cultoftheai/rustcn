//! A GPUI app showing one shadcn/ui block per window, built from the `rustcn` components.
//!
//! `cargo run -p rustcn_blocks -- <block> [light|dark] [width height]` opens the block in a
//! window of the given logical size, 1440×900 by default.

mod assets;
mod blocks;
mod root;

use gpui::{
    App, Application, Bounds, Pixels, Size, TitlebarOptions, WindowBounds, WindowOptions,
    prelude::*, px, size,
};

use blocks::BlockFactory;
use root::Root;
use rustcn::Theme;

const USAGE: &str = "usage: rustcn_blocks <block> [light|dark] [width height]";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (name, factory) = block(args.first().map(String::as_str));
    let dark = args.get(1).is_some_and(|mode| mode == "dark");
    let window_size = window_size(args.get(2..).unwrap_or_default());
    Application::new()
        .with_assets(assets::Assets)
        .run(move |cx: &mut App| {
            rustcn::init(cx);
            if dark {
                Theme::toggle(cx);
            }
            open_window(name, factory, window_size, cx);
            cx.on_window_closed(|cx| cx.quit()).detach();
            cx.activate(true);
        });
}

/// The registered block called `name`.
fn block(name: Option<&str>) -> (&'static str, BlockFactory) {
    let found = blocks::all()
        .into_iter()
        .find(|(block, _)| Some(*block) == name);
    found.unwrap_or_else(|| {
        let names: Vec<_> = blocks::all().iter().map(|(block, _)| *block).collect();
        exit_with(format!("{USAGE}\nblocks: {}", names.join(", ")))
    })
}

/// The logical window size given as `[width height]`, 1440×900 when none is given.
fn window_size(args: &[String]) -> Size<Pixels> {
    match args {
        [] => size(px(1440.), px(900.)),
        [width, height] => size(pixels(width), pixels(height)),
        _ => exit_with(USAGE.to_string()),
    }
}

/// The logical pixels written in `arg`.
fn pixels(arg: &str) -> Pixels {
    arg.parse()
        .map(px)
        .unwrap_or_else(|_| exit_with(format!("not a size in pixels: {arg}")))
}

/// Prints `message` and exits. A panic inside the running app aborts it, and macOS then shows
/// its crash dialog.
fn exit_with(message: String) -> ! {
    eprintln!("error: {message}");
    std::process::exit(2)
}

/// Opens the window of the block `name`, `window_size` large, centered on the screen.
fn open_window(name: &str, factory: BlockFactory, window_size: Size<Pixels>, cx: &mut App) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            window_size,
            cx,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some(format!("{name} – rustcn blocks").into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    cx.open_window(options, |window, cx| {
        cx.new(|cx| Root::new(factory, window, cx))
    })
    .map(|_| ())
    .unwrap_or_else(|error| exit_with(format!("failed to open the window: {error}")));
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use rustcn::ThemeMode;

    use super::*;

    #[gpui::test]
    fn renders_every_block_in_both_themes(cx: &mut TestAppContext) {
        cx.update(rustcn::init);
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            cx.update(|cx| Theme::set_mode(mode, cx));
            for (_, factory) in blocks::all() {
                let (_, window_cx) =
                    cx.add_window_view(|window, cx| Root::new(factory, window, cx));
                window_cx.run_until_parked();
            }
        }
    }

    #[test]
    fn window_size_defaults_to_1440_by_900() {
        assert_eq!(window_size(&[]), size(px(1440.), px(900.)));
        let args = ["1280".to_string(), "800".to_string()];
        assert_eq!(window_size(&args), size(px(1280.), px(800.)));
    }
}
