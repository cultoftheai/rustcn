//! Window tests of `Pagination`.

use gpui::{AnyElement, TestAppContext, div, prelude::*, px, size};
use rustcn::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationLink, PaginationNext,
    PaginationPrevious,
};

use crate::support::{Log, click, measure, open_window, target};

#[gpui::test]
fn pagination_centers_its_content(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .w(px(200.))
            .debug_selector(|| "root".into())
            .child(Pagination::new().child(div().debug_selector(|| "child".into()).size(px(32.))))
            .into_any_element()
    });
    let root = cx.debug_bounds("root").expect("root was not rendered");
    let child = cx.debug_bounds("child").expect("child was not rendered");
    assert_eq!(root.size.width, px(200.));
    assert_eq!(child.origin.x - root.origin.x, px(84.));
}

#[gpui::test]
fn content_places_items_2px_apart(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        PaginationContent::new()
            .child(square())
            .child(square())
            .into_any_element()
    });
    assert_eq!(measured, size(px(22.), px(10.)));
}

#[gpui::test]
fn pagination_link_is_a_32px_square(cx: &mut TestAppContext) {
    let measured = measure(cx, || PaginationLink::new().child("1").into_any_element());
    assert_eq!(measured, size(px(32.), px(32.)));
}

#[gpui::test]
fn pagination_link_click_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "link",
            PaginationLink::new()
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child("1"),
        )
        .into_any_element()
    });
    click(cx, "link");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn previous_and_next_are_32px_high(cx: &mut TestAppContext) {
    let previous = measure(cx, || PaginationPrevious::new().into_any_element());
    let next = measure(cx, || PaginationNext::new().into_any_element());
    assert_eq!(previous.height, px(32.));
    assert_eq!(next.height, px(32.));
}

#[gpui::test]
fn previous_and_next_clicks_call_handlers(cx: &mut TestAppContext) {
    let clicks: Log<&'static str> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let previous_log = log.clone();
        let next_log = log.clone();
        div()
            .child(target(
                "previous",
                PaginationPrevious::new()
                    .size_full()
                    .on_click(move |_, _, _| previous_log.borrow_mut().push("previous")),
            ))
            .child(target(
                "next",
                PaginationNext::new()
                    .size_full()
                    .on_click(move |_, _, _| next_log.borrow_mut().push("next")),
            ))
            .into_any_element()
    });
    click(cx, "previous");
    click(cx, "next");
    assert_eq!(*clicks.borrow(), ["previous", "next"]);
}

#[gpui::test]
fn ellipsis_is_a_32px_square(cx: &mut TestAppContext) {
    let measured = measure(cx, || PaginationEllipsis::new().into_any_element());
    assert_eq!(measured, size(px(32.), px(32.)));
}

#[gpui::test]
fn auto_width_pagination_fits_its_content(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Pagination::new()
            .w_auto()
            .child(div().size(px(32.)))
            .into_any_element()
    });
    assert_eq!(measured.width, px(32.));
}

fn square() -> AnyElement {
    div().size(px(10.)).into_any_element()
}
