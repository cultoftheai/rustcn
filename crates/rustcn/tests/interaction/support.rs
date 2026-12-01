//! Helpers shared by the window tests: a test window, clicks and measurements.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window, div,
    prelude::*, px,
};

pub(crate) type Log<T> = Rc<RefCell<Vec<T>>>;
type BuildFn = dyn Fn(&mut Window, &mut Context<Harness>) -> gpui::AnyElement;

/// A test view rendering whatever its closure builds.
pub(crate) struct Harness {
    build: Box<BuildFn>,
}

impl Render for Harness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.build)(window, cx))
    }
}

pub(crate) fn open_window(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut Context<Harness>) -> gpui::AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(rustcn::init);
    let (_, cx) = cx.add_window_view(|_, _| Harness {
        build: Box::new(build),
    });
    cx.run_until_parked();
    cx
}

pub(crate) fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).expect("element was not rendered");
    cx.simulate_click(bounds.center(), Modifiers::none());
}

pub(crate) fn target(selector: &'static str, element: impl IntoElement) -> impl IntoElement {
    div()
        .debug_selector(move || selector.into())
        .w(px(100.))
        .h(px(40.))
        .child(element)
}

pub(crate) fn measure(
    cx: &mut TestAppContext,
    build: impl Fn() -> gpui::AnyElement + 'static,
) -> gpui::Size<gpui::Pixels> {
    let cx = open_window(cx, move |_, _| {
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(div().debug_selector(|| "measured".into()).child(build()))
            .into_any_element()
    });
    cx.debug_bounds("measured")
        .expect("element was not rendered")
        .size
}

pub(crate) fn rerender(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}
