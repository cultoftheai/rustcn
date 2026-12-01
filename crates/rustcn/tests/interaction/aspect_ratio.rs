//! Window tests of `AspectRatio`.

use gpui::{TestAppContext, div, prelude::*, px};
use rustcn::AspectRatio;

use crate::support::{measure, open_window};

fn fill() -> gpui::Div {
    div()
        .debug_selector(|| "fill".into())
        .absolute()
        .inset_0()
        .size_full()
}

#[gpui::test]
fn ratio_sets_height_from_width(cx: &mut TestAppContext) {
    let cases = [
        (16. / 9., 384., 216.),
        (1., 192., 192.),
        (9. / 16., 144., 256.),
    ];
    for (ratio, width, height) in cases {
        let size = measure(cx, move || {
            AspectRatio::new()
                .ratio(ratio)
                .w(px(width))
                .into_any_element()
        });
        assert_eq!(size.width, px(width), "{ratio}");
        assert!(
            (size.height - px(height)).abs() < px(0.5),
            "{ratio}: {size:?}"
        );
    }
}

#[gpui::test]
fn max_width_caps_width_before_ratio_sets_height(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .w(px(800.))
            .child(
                AspectRatio::new()
                    .ratio(16. / 9.)
                    .w_full()
                    .max_w(px(384.))
                    .child(fill()),
            )
            .into_any_element()
    });
    let fill = cx.debug_bounds("fill").expect("fill was not rendered");
    assert_eq!(fill.size.width, px(384.));
    assert!((fill.size.height - px(216.)).abs() < px(0.5), "{fill:?}");
}

#[gpui::test]
fn absolute_child_covers_the_box(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                div()
                    .debug_selector(|| "box".into())
                    .child(AspectRatio::new().ratio(16. / 9.).w(px(384.)).child(fill())),
            )
            .into_any_element()
    });
    let fill = cx.debug_bounds("fill").expect("fill was not rendered");
    let frame = cx.debug_bounds("box").expect("box was not rendered");
    assert_eq!(fill, frame);
}
