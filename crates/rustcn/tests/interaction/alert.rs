//! Window tests of `Alert`.

use gpui::{TestAppContext, div, prelude::*, px, red};
use rustcn::{Alert, Button, Icon, IconName};

use crate::support::{Log, click, measure, open_window, target};

#[gpui::test]
fn alert_action_button_receives_clicks(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Alert::new()
            .title("Dark mode is now available")
            .action(target(
                "action",
                Button::new()
                    .size_full()
                    .on_click(move |_, _, _| log.borrow_mut().push(()))
                    .child("Enable"),
            ))
            .into_any_element()
    });
    click(cx, "action");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn alert_icon_sits_left_of_title(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Alert::new()
            .icon(
                div()
                    .debug_selector(|| "icon".into())
                    .child(Icon::new(IconName::Info)),
            )
            .title(div().debug_selector(|| "title".into()).child("Heads up!"))
            .into_any_element()
    });
    let icon = cx.debug_bounds("icon").expect("icon was not rendered");
    let title = cx.debug_bounds("title").expect("title was not rendered");
    assert_eq!(title.origin.x, icon.origin.x + icon.size.width + px(8.));
}

#[gpui::test]
fn text_color_keeps_alert_text_size(cx: &mut TestAppContext) {
    let plain = measure(cx, || Alert::new().title("Heads up!").into_any_element());
    let colored = measure(cx, || {
        Alert::new()
            .text_color(red())
            .title("Heads up!")
            .into_any_element()
    });
    assert_eq!(colored, plain);
}
