//! Window tests of `Attachment`.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Bounds, Modifiers, Pixels, ScrollDelta, ScrollHandle, ScrollWheelEvent, StyledText,
    TestAppContext, TextLayout, TouchPhase, VisualTestContext, div, point, prelude::*, px, size,
};
use rustcn::{
    Attachment, AttachmentAction, AttachmentGroup, AttachmentMedia, AttachmentOrientation,
    AttachmentSize, IconName,
};

use crate::support::{Log, measure, open_window, rerender};

/// Opens a 200px wide card with a titled attachment and one action. The action logs to
/// `actions`; the attachment logs to `cards` when `clickable`.
fn card(
    cx: &mut TestAppContext,
    clickable: bool,
    actions: Log<()>,
    cards: Log<()>,
) -> &mut VisualTestContext {
    open_window(cx, move |_, _| {
        let (actions, cards) = (actions.clone(), cards.clone());
        let attachment = Attachment::new().w_full().title("report.pdf").child(
            AttachmentAction::new()
                .icon(IconName::X)
                .on_click(move |_, _, _| actions.borrow_mut().push(())),
        );
        let attachment = if clickable {
            attachment.on_click(move |_, _, _| cards.borrow_mut().push(()))
        } else {
            attachment
        };
        div()
            .debug_selector(|| "card".into())
            .w(px(200.))
            .flex()
            .child(attachment)
            .into_any_element()
    })
}

fn click_at(cx: &mut VisualTestContext, x: impl Fn(Bounds<Pixels>) -> Pixels) {
    let bounds = cx.debug_bounds("card").expect("element was not rendered");
    cx.simulate_click(point(x(bounds), bounds.center().y), Modifiers::none());
}

#[gpui::test]
fn action_click_calls_its_handler(cx: &mut TestAppContext) {
    let (actions, cards) = (Log::default(), Log::default());
    let cx = card(cx, false, actions.clone(), cards);
    click_at(cx, |card| card.right() - px(23.));
    assert_eq!(actions.borrow().len(), 1);
}

#[gpui::test]
fn clicking_attachment_calls_on_click(cx: &mut TestAppContext) {
    let (actions, cards) = (Log::default(), Log::default());
    let cx = card(cx, true, actions.clone(), cards.clone());
    click_at(cx, |card| card.left() + px(20.));
    assert_eq!(cards.borrow().len(), 1);
    assert!(actions.borrow().is_empty());
}

#[gpui::test]
fn action_click_does_not_reach_attachment_on_click(cx: &mut TestAppContext) {
    let (actions, cards) = (Log::default(), Log::default());
    let cx = card(cx, true, actions.clone(), cards.clone());
    click_at(cx, |card| card.right() - px(23.));
    assert_eq!(actions.borrow().len(), 1);
    assert!(cards.borrow().is_empty());
}

#[gpui::test]
fn attachment_height_follows_size(cx: &mut TestAppContext) {
    let cases = [
        (AttachmentSize::Default, 58.),
        (AttachmentSize::Small, 46.),
        (AttachmentSize::ExtraSmall, 38.),
    ];
    for (attachment_size, height) in cases {
        let measured = measure(cx, move || {
            Attachment::new()
                .size(attachment_size)
                .media(AttachmentMedia::Icon(IconName::FileText))
                .title("a")
                .into_any_element()
        });
        assert_eq!(measured.height, px(height), "{attachment_size:?}");
    }
}

#[gpui::test]
fn horizontal_attachment_is_at_least_160px_wide(cx: &mut TestAppContext) {
    let measured = measure(cx, || Attachment::new().title("a").into_any_element());
    assert_eq!(measured.width, px(160.));
}

#[gpui::test]
fn attachment_keeps_its_min_width_in_a_narrow_row(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .debug_selector(|| "row".into())
            .flex()
            .w(px(100.))
            .child(Attachment::new().title("a"))
            .child(
                div()
                    .debug_selector(|| "after".into())
                    .w(px(10.))
                    .h(px(10.)),
            )
            .into_any_element()
    });
    let row = cx.debug_bounds("row").expect("row was not rendered");
    let after = cx.debug_bounds("after").expect("after was not rendered");
    assert_eq!(after.left() - row.left(), px(160.));
}

#[gpui::test]
fn vertical_attachment_with_content_is_120px_wide(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Attachment::new()
            .orientation(AttachmentOrientation::Vertical)
            .media(AttachmentMedia::Icon(IconName::FileText))
            .title("a")
            .into_any_element()
    });
    assert_eq!(measured.width, px(120.));
}

#[gpui::test]
fn vertical_attachment_without_content_is_96px_square(cx: &mut TestAppContext) {
    let measured = measure(cx, || {
        Attachment::new()
            .orientation(AttachmentOrientation::Vertical)
            .media(AttachmentMedia::Icon(IconName::FileText))
            .into_any_element()
    });
    assert_eq!(measured, size(px(96.), px(96.)));
}

#[gpui::test]
fn group_places_children_in_one_row_12px_apart(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        div()
            .debug_selector(|| "group".into())
            .child(
                AttachmentGroup::new()
                    .w(px(150.))
                    .child(
                        div()
                            .debug_selector(|| "a".into())
                            .flex_none()
                            .w(px(100.))
                            .h(px(40.)),
                    )
                    .child(
                        div()
                            .debug_selector(|| "b".into())
                            .flex_none()
                            .w(px(100.))
                            .h(px(40.)),
                    ),
            )
            .into_any_element()
    });
    let group = cx.debug_bounds("group").expect("group was not rendered");
    let a = cx.debug_bounds("a").expect("a was not rendered");
    let b = cx.debug_bounds("b").expect("b was not rendered");
    assert_eq!(b.left() - a.left(), px(112.));
    assert_eq!(b.top(), a.top());
    assert_eq!(a.top() - group.top(), px(4.));
}

#[gpui::test]
fn scroll_gesture_over_group_moves_only_its_axis(cx: &mut TestAppContext) {
    let page = ScrollHandle::new();
    let tracked = page.clone();
    let cx = open_window(cx, move |_, _| {
        div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&tracked)
            .child(
                AttachmentGroup::new()
                    .w(px(150.))
                    .child(
                        div()
                            .debug_selector(|| "a".into())
                            .flex_none()
                            .w(px(100.))
                            .h(px(40.)),
                    )
                    .child(div().flex_none().w(px(100.)).h(px(40.))),
            )
            .child(div().h(px(2000.)))
            .into_any_element()
    });
    let start = cx.debug_bounds("a").expect("a was not rendered");
    cx.simulate_mouse_move(start.center(), None, Modifiers::none());

    swipe(cx, start.center(), &[(0., 0.), (-10., -2.), (-2., -6.)]);
    let swiped = cx.debug_bounds("a").expect("a was not rendered");
    assert_eq!(swiped.left() - start.left(), px(-12.));
    assert_eq!(page.offset().y, px(0.));

    swipe(cx, start.center(), &[(0., 0.), (1., -10.), (-3., -10.)]);
    let scrolled = cx.debug_bounds("a").expect("a was not rendered");
    assert_eq!(scrolled.left(), swiped.left());
    assert_eq!(page.offset().y, px(-20.));
}

/// Sends one trackpad gesture: the first delta starts it, the others move it.
fn swipe(cx: &mut VisualTestContext, position: gpui::Point<Pixels>, deltas: &[(f32, f32)]) {
    for (ix, (x, y)) in deltas.iter().enumerate() {
        cx.simulate_event(ScrollWheelEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(*x), px(*y))),
            touch_phase: if ix == 0 {
                TouchPhase::Started
            } else {
                TouchPhase::Moved
            },
            ..Default::default()
        });
        cx.run_until_parked();
    }
}

/// Renders `attachment` with `title` in a 384px wide column and returns the title as laid out.
fn laid_out_title(
    cx: &mut TestAppContext,
    title: &'static str,
    attachment: impl Fn() -> Attachment + 'static,
) -> String {
    laid_out_title_in(cx, title, px(384.), attachment)
}

/// Renders `attachment` with `title` at the start of a `width` wide column and returns the title
/// as laid out after the frames that measure it.
fn laid_out_title_in(
    cx: &mut TestAppContext,
    title: &'static str,
    width: Pixels,
    attachment: impl Fn() -> Attachment + 'static,
) -> String {
    let layout: Rc<RefCell<Option<TextLayout>>> = Rc::default();
    let slot = layout.clone();
    let cx = open_window(cx, move |_, _| {
        let text = StyledText::new(title);
        slot.borrow_mut().replace(text.layout().clone());
        div()
            .w(width)
            .flex()
            .flex_col()
            .items_start()
            .child(attachment().title(text).description("PDF"))
            .into_any_element()
    });
    rerender(cx);
    rerender(cx);
    let text = layout.borrow().as_ref().map(TextLayout::text);
    text.unwrap_or_default()
}

#[gpui::test]
fn title_that_fits_is_not_cut(cx: &mut TestAppContext) {
    let title = laid_out_title(cx, "sales-dashboard.pdf", || {
        Attachment::new()
            .w_full()
            .media(AttachmentMedia::Icon(IconName::FileText))
    });
    assert_eq!(title, "sales-dashboard.pdf");
}

#[gpui::test]
fn long_title_is_cut_with_an_ellipsis(cx: &mut TestAppContext) {
    let title = laid_out_title(cx, "office-reference.jpg", || {
        Attachment::new()
            .orientation(AttachmentOrientation::Vertical)
            .media(AttachmentMedia::Icon(IconName::FileText))
    });
    assert!(title.ends_with('…'), "{title}");
    assert!(title.len() < "office-reference.jpg".len(), "{title}");
}

#[gpui::test]
fn attachment_without_width_fits_its_title(cx: &mut TestAppContext) {
    let title = laid_out_title_in(cx, "sales-dashboard.pdf", px(384.), || {
        Attachment::new()
            .media(AttachmentMedia::Icon(IconName::FileText))
            .child(AttachmentAction::new().icon(IconName::Download))
    });
    assert_eq!(title, "sales-dashboard.pdf");
}

#[gpui::test]
fn horizontal_title_is_cut_when_the_row_is_too_narrow(cx: &mut TestAppContext) {
    let title = laid_out_title_in(cx, "quarterly-sales-dashboard-final.pdf", px(200.), || {
        Attachment::new()
            .w_full()
            .media(AttachmentMedia::Icon(IconName::FileText))
    });
    assert!(title.ends_with('…'), "{title}");
}
