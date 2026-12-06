//! A GPUI app documenting the `rustcn` components, modelled on the shadcn/ui docs.
//!
//! `cargo run -p rustcn_demo -- [page] [light|dark] [section]` opens the page
//! `docs/<page>.md` first, in the given theme, scrolled to its `## <section>` heading.

mod assets;
mod docs;
mod examples;
mod layout;
mod markdown;
mod model;
mod pages;

use gpui::{
    App, Application, Bounds, Focusable, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions,
    prelude::*, px, size,
};

use docs::Docs;
use rustcn::Theme;

gpui::actions!(rustcn_demo, [ToggleTheme, Quit]);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let start_page = args.first().map(|name| start_page(name));
    let dark = args.get(1).is_some_and(|mode| mode == "dark");
    let section = start_page
        .zip(args.get(2))
        .map(|(page, title)| section_block(page, title));
    Application::new()
        .with_assets(assets::Assets)
        .run(move |cx: &mut App| {
            rustcn::init(cx);
            if dark {
                Theme::toggle(cx);
            }
            bind_keys(cx);
            cx.on_action(|_: &Quit, cx| cx.quit());
            open_window(start_page, section, cx);
            cx.activate(true);
        });
}

/// The index of the page `docs/<name>.md`.
fn start_page(name: &str) -> usize {
    pages::index_of(name).unwrap_or_else(|| exit_with(format!("no page docs/{name}.md")))
}

/// The block index of the `## <title>` heading of the page at `page`.
fn section_block(page: usize, title: &str) -> usize {
    let headings: Vec<_> = pages::all()[page].headings().collect();
    let block = headings.iter().find(|(_, heading)| heading == title);
    block.map(|(ix, _)| *ix).unwrap_or_else(|| {
        let names: Vec<_> = headings
            .iter()
            .map(|(_, heading)| heading.as_ref())
            .collect();
        exit_with(format!(
            "no heading \"{title}\"; the page has: {}",
            names.join(", ")
        ))
    })
}

/// Prints `message` and exits before the app starts. A panic inside the running app aborts it,
/// and macOS then shows its crash dialog.
fn exit_with(message: String) -> ! {
    eprintln!("error: {message}");
    std::process::exit(2)
}

/// Binds the app shortcuts; `secondary` is cmd on macOS and ctrl elsewhere.
fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("secondary-shift-t", ToggleTheme, Some("Docs")),
        KeyBinding::new("secondary-q", Quit, None),
    ]);
}

/// Opens the docs window on `start_page`, scrolled to its block `section`, and focuses its
/// root view so its key context is active.
fn open_window(start_page: Option<usize>, section: Option<usize>, cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1440.), px(900.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions {
            title: Some("rustcn docs".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    cx.open_window(options, |window, cx| {
        let docs = cx.new(|cx| {
            let mut docs = Docs::new(window, cx);
            if let Some(ix) = start_page {
                docs.open(ix, cx);
            }
            if let Some(block) = section {
                docs.scroll_to_block(block, cx);
            }
            docs
        });
        window.focus(&docs.focus_handle(cx));
        docs
    })
    .expect("failed to open the docs window");
}

#[cfg(test)]
mod tests {
    use gpui::{
        Modifiers, Pixels, Point, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext,
        point,
    };
    use rustcn::{ActiveTheme, ThemeMode};

    use super::*;

    #[gpui::test]
    fn renders_every_page_in_both_themes(cx: &mut TestAppContext) {
        cx.update(|cx| {
            rustcn::init(cx);
            bind_keys(cx);
        });
        let (docs, cx) = cx.add_window_view(Docs::new);
        cx.update(|window, cx| window.focus(&docs.focus_handle(cx)));
        let page_count = docs.read_with(cx, |docs, _| docs.pages.len());

        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            assert_eq!(cx.update(|_, cx| cx.theme().mode()), mode);
            for ix in 0..page_count {
                docs.update(cx, |docs, cx| docs.open(ix, cx));
                cx.run_until_parked();
                docs.update(cx, |docs, cx| {
                    expand_examples_and_scroll_to_last_heading(docs, cx)
                });
                cx.run_until_parked();
            }
            cx.simulate_keystrokes("secondary-shift-t");
        }

        let example_views = docs.read_with(cx, |docs, _| docs.views.len());
        let stateful_examples = docs.read_with(cx, |docs, _| {
            docs.pages
                .iter()
                .flat_map(|page| page.examples())
                .filter(|example| matches!(example.preview, model::Preview::View(_)))
                .map(|example| example.name)
                .collect::<std::collections::HashSet<_>>()
                .len()
        });
        assert_eq!(example_views, stateful_examples);
    }

    fn expand_examples_and_scroll_to_last_heading(docs: &mut Docs, cx: &mut gpui::Context<Docs>) {
        let names: Vec<_> = docs.page().examples().map(|example| example.name).collect();
        for name in names {
            docs.expand(name, cx);
        }
        if let Some((ix, _)) = docs.page().headings().last() {
            docs.scroll_to_block(ix, cx);
        }
    }

    #[gpui::test]
    fn expanded_code_scrolls_the_page_once_at_its_bottom(cx: &mut TestAppContext) {
        cx.update(rustcn::init);
        let (docs, cx) = cx.add_window_view(Docs::new);
        let (page, block) = docs.read_with(cx, |docs, _| find_example(docs, "alert_demo"));
        docs.update(cx, |docs, cx| {
            docs.open(page, cx);
            docs.expand("alert_demo", cx);
            docs.scroll_to_block(block, cx);
        });
        cx.run_until_parked();
        let (code, content) = docs.read_with(cx, |docs, _| {
            (docs.expanded["alert_demo"].clone(), docs.scroll.clone())
        });
        let position = code.bounds().center();
        cx.simulate_mouse_move(position, None, Modifiers::none());
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let page_offset = content.offset().y;
        assert!(code.max_offset().height > px(0.));

        for _ in 0..10 {
            if code.offset().y <= -code.max_offset().height {
                break;
            }
            scroll_down(cx, position);
            assert_eq!(content.offset().y, page_offset);
        }
        assert_eq!(code.offset().y, -code.max_offset().height);

        scroll_down(cx, position);
        assert!(content.offset().y < page_offset);
    }

    #[gpui::test]
    fn long_code_lines_scroll_horizontally_inside_the_code(cx: &mut TestAppContext) {
        cx.update(rustcn::init);
        let (docs, cx) = cx.add_window_view(Docs::new);
        let (page, block) = docs.read_with(cx, |docs, _| find_example(docs, "accordion_basic"));
        docs.update(cx, |docs, cx| {
            docs.open(page, cx);
            docs.expand("accordion_basic", cx);
            docs.scroll_to_block(block, cx);
        });
        cx.run_until_parked();
        let (code, content) = docs.read_with(cx, |docs, _| {
            (
                docs.expanded["accordion_basic"].clone(),
                docs.scroll.clone(),
            )
        });
        let position = code.bounds().center();
        cx.simulate_mouse_move(position, None, Modifiers::none());
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let page_offset = content.offset();
        assert!(code.max_offset().width > px(0.));

        cx.simulate_event(ScrollWheelEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(-40.), px(0.))),
            ..Default::default()
        });
        cx.run_until_parked();
        assert_eq!(code.offset().x, px(-40.));
        assert_eq!(content.offset(), page_offset);
    }

    #[gpui::test]
    fn clicked_heading_is_active_at_once_and_until_the_page_scrolls(cx: &mut TestAppContext) {
        cx.update(rustcn::init);
        let (docs, cx) = cx.add_window_view(Docs::new);
        let page = pages::index_of("code-block").expect("page exists");
        docs.update(cx, |docs, cx| docs.open(page, cx));
        cx.run_until_parked();
        let wrap = docs.read_with(cx, |docs, _| heading(docs, "Wrap"));

        docs.update(cx, |docs, cx| docs.scroll_to_block(wrap, cx));
        assert_eq!(
            docs.read_with(cx, |docs, _| docs.active_heading()),
            Some(wrap)
        );
        cx.run_until_parked();
        assert_eq!(
            docs.read_with(cx, |docs, _| docs.active_heading()),
            Some(wrap)
        );

        let content = docs.read_with(cx, |docs, _| docs.scroll.bounds());
        scroll_down(cx, content.center());
        let selected = docs.read_with(cx, |docs, _| docs.selected_heading);
        assert_eq!(selected, None);
    }

    #[gpui::test]
    fn last_heading_is_active_at_the_end_of_the_page(cx: &mut TestAppContext) {
        cx.update(rustcn::init);
        let (docs, cx) = cx.add_window_view(Docs::new);
        let page = pages::index_of("button").expect("page exists");
        docs.update(cx, |docs, cx| docs.open(page, cx));
        cx.run_until_parked();

        let (active, last) = docs.read_with(cx, |docs, _| {
            let end = -docs.scroll.max_offset().height;
            docs.scroll.set_offset(point(px(0.), end));
            let last = docs.page().headings().last().map(|(ix, _)| ix);
            (docs.active_heading(), last)
        });
        assert_eq!(active, last);
    }

    #[gpui::test]
    fn sidebar_scrolls_to_the_open_page_only_when_hidden(cx: &mut TestAppContext) {
        cx.update(rustcn::init);
        let (docs, cx) = cx.add_window_view(Docs::new);
        cx.run_until_parked();
        let (sidebar, page_count) = docs.read_with(cx, |docs, _| {
            (docs.sidebar_scroll.clone(), docs.pages.len())
        });

        open_page(&docs, cx, 2);
        assert_eq!(sidebar.offset().y, px(0.));
        for ix in [
            page_count - 1,
            pages::index_of("field").expect("page exists"),
            0,
        ] {
            open_page(&docs, cx, ix);
            let row = docs.read_with(cx, |docs, _| docs.sidebar_row(ix).expect("item exists"));
            let item = sidebar.bounds_for_item(row).expect("item was laid out");
            let top = item.top() + sidebar.offset().y;
            let bottom = item.bottom() + sidebar.offset().y;
            assert!(top >= sidebar.bounds().top(), "page {ix}");
            assert!(bottom <= sidebar.bounds().bottom(), "page {ix}");
        }
    }

    #[gpui::test]
    fn sidebar_shows_the_start_page(cx: &mut TestAppContext) {
        cx.update(rustcn::init);
        let ix = pages::index_of("ai-chat").expect("page exists");
        let (docs, cx) = cx.add_window_view(|window, cx| {
            let mut docs = Docs::new(window, cx);
            docs.open(ix, cx);
            docs
        });
        cx.run_until_parked();
        let (sidebar, row) = docs.read_with(cx, |docs, _| {
            (
                docs.sidebar_scroll.clone(),
                docs.sidebar_row(ix).expect("item exists"),
            )
        });
        let item = sidebar.bounds_for_item(row).expect("item was laid out");
        assert!(item.bottom() + sidebar.offset().y <= sidebar.bounds().bottom());
    }

    fn open_page(docs: &gpui::Entity<Docs>, cx: &mut VisualTestContext, ix: usize) {
        docs.update(cx, |docs, cx| docs.open(ix, cx));
        cx.run_until_parked();
    }

    fn heading(docs: &Docs, title: &str) -> usize {
        docs.page()
            .headings()
            .find(|(_, heading)| heading == title)
            .map(|(ix, _)| ix)
            .expect("heading exists")
    }

    fn find_example(docs: &Docs, name: &str) -> (usize, usize) {
        docs.pages
            .iter()
            .enumerate()
            .find_map(|(page, content)| {
                content
                    .blocks
                    .iter()
                    .position(|block| matches!(block, model::Block::Preview(example, _) if example.name == name))
                    .map(|block| (page, block))
            })
            .expect("example exists")
    }

    fn scroll_down(cx: &mut VisualTestContext, position: Point<Pixels>) {
        cx.simulate_event(ScrollWheelEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(-40.))),
            ..Default::default()
        });
        cx.run_until_parked();
    }

    #[test]
    fn every_example_is_shown() {
        let pages = pages::all();
        let mut shown: Vec<_> = pages
            .iter()
            .flat_map(|page| page.examples())
            .map(|example| example.name)
            .collect();
        let mut registered: Vec<_> = examples::all().iter().map(|example| example.name).collect();
        shown.sort();
        shown.dedup();
        registered.sort();
        assert_eq!(shown, registered);
    }
}
