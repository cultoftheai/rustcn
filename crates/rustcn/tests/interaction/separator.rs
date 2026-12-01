//! Window tests of `Separator`.

use gpui::{TestAppContext, VisualTestContext, div, prelude::*, px};
use rustcn::{Separator, SeparatorOrientation};

use crate::support::open_window;

fn stacked(cx: &mut TestAppContext, separator: fn() -> Separator) -> &mut VisualTestContext {
    open_window(cx, move |_, _| {
        div()
            .w(px(200.))
            .flex()
            .flex_col()
            .child(div().debug_selector(|| "above".into()).h(px(10.)))
            .child(separator())
            .child(div().debug_selector(|| "below".into()).h(px(10.)))
            .into_any_element()
    })
}

#[gpui::test]
fn horizontal_separator_is_1px_high(cx: &mut TestAppContext) {
    let cx = stacked(cx, Separator::new);
    let above = cx.debug_bounds("above").expect("above was not rendered");
    let below = cx.debug_bounds("below").expect("below was not rendered");
    assert_eq!(below.top() - above.bottom(), px(1.));
}

#[gpui::test]
fn vertical_separator_is_1px_wide(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .flex()
            .items_center()
            .h(px(20.))
            .child(div().debug_selector(|| "left".into()).size(px(10.)))
            .child(Separator::new().orientation(SeparatorOrientation::Vertical))
            .child(div().debug_selector(|| "right".into()).size(px(10.)))
            .into_any_element()
    });
    let left = cx.debug_bounds("left").expect("left was not rendered");
    let right = cx.debug_bounds("right").expect("right was not rendered");
    assert_eq!(right.left() - left.right(), px(1.));
}

#[gpui::test]
fn style_overrides_thickness(cx: &mut TestAppContext) {
    let cx = stacked(cx, || Separator::new().h(px(4.)));
    let above = cx.debug_bounds("above").expect("above was not rendered");
    let below = cx.debug_bounds("below").expect("below was not rendered");
    assert_eq!(below.top() - above.bottom(), px(4.));
}
