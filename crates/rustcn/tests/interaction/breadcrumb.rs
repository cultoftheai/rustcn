//! Window tests of `Breadcrumb`.

use gpui::{AnyElement, TestAppContext, div, prelude::*, px, size};
use rustcn::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbPage,
    BreadcrumbSeparator,
};

use crate::support::{Log, click, measure, open_window, target};

fn home_breadcrumb() -> Breadcrumb {
    Breadcrumb::new()
        .child(BreadcrumbItem::new().child(BreadcrumbLink::new().child("Home")))
        .child(BreadcrumbSeparator::new())
        .child(BreadcrumbItem::new().child(BreadcrumbPage::new().child("Breadcrumb")))
}

#[gpui::test]
fn breadcrumb_is_one_20px_row(cx: &mut TestAppContext) {
    let size = measure(cx, || home_breadcrumb().into_any_element());
    assert_eq!(size.height, px(20.));
}

#[gpui::test]
fn narrow_breadcrumb_wraps(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        div().w(px(60.)).child(home_breadcrumb()).into_any_element()
    });
    assert!(size.height > px(20.), "{size:?}");
}

#[gpui::test]
fn item_places_children_4px_apart(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        BreadcrumbItem::new()
            .child(square())
            .child(square())
            .into_any_element()
    });
    assert_eq!(measured, size(px(24.), px(10.)));
}

#[gpui::test]
fn breadcrumb_link_click_calls_handler(cx: &mut TestAppContext) {
    let clicks: Log<()> = Log::default();
    let log = clicks.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        target(
            "link",
            BreadcrumbLink::new()
                .size_full()
                .on_click(move |_, _, _| log.borrow_mut().push(()))
                .child("Home"),
        )
        .into_any_element()
    });
    click(cx, "link");
    assert_eq!(clicks.borrow().len(), 1);
}

#[gpui::test]
fn default_separator_is_a_14px_chevron(cx: &mut TestAppContext) {
    let measured = measure(cx, || BreadcrumbSeparator::new().into_any_element());
    assert_eq!(measured, size(px(14.), px(14.)));
}

#[gpui::test]
fn separator_children_replace_the_chevron(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        BreadcrumbSeparator::new()
            .child(div().w(px(30.)).h(px(10.)))
            .into_any_element()
    });
    assert_eq!(measured, size(px(30.), px(10.)));
}

#[gpui::test]
fn ellipsis_is_a_20px_square(cx: &mut TestAppContext) {
    let measured = measure(cx, || BreadcrumbEllipsis::new().into_any_element());
    assert_eq!(measured, size(px(20.), px(20.)));
}

fn square() -> AnyElement {
    div().size(px(10.)).into_any_element()
}
