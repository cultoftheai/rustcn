//! Window tests of `MessageScroller`.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    Bounds, Entity, Modifiers, Pixels, Point, ScrollDelta, ScrollHandle, ScrollWheelEvent,
    SharedString, TestAppContext, VisualTestContext, div, point, prelude::*, px,
};
use rustcn::{
    MessageScroller, MessageScrollerButton, MessageScrollerContent, MessageScrollerItem,
    MessageScrollerPosition, MessageScrollerScrollable, MessageScrollerState,
};

use crate::support::{Log, open_window, rerender};

/// A row of a test transcript: its id, whether it is an anchor, and its height.
#[derive(Clone)]
struct Spec {
    id: &'static str,
    anchor: bool,
    height: f32,
}

type Rows = Rc<RefCell<Vec<Spec>>>;
type Style = fn(MessageScrollerContent) -> MessageScrollerContent;

const IDS: [&str; 13] = [
    "m0", "m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8", "m9", "p0", "p1", "p2",
];

/// `count` rows of `height` with the ids m0, m1, ...
fn rows(count: usize, height: f32) -> Rows {
    Rc::new(RefCell::new(
        IDS[..count]
            .iter()
            .map(|id| Spec {
                id,
                anchor: false,
                height,
            })
            .collect(),
    ))
}

fn no_gap(content: MessageScrollerContent) -> MessageScrollerContent {
    content.gap_0()
}

/// The test transcript in a 300px wide frame of `height`, with a scroll button. Each row is
/// clickable and logs its id.
struct Setup {
    state: Option<Entity<MessageScrollerState>>,
    rows: Rows,
    height: f32,
    style: Style,
    clicks: Log<&'static str>,
}

impl Setup {
    fn new(state: Option<Entity<MessageScrollerState>>, rows: Rows) -> Self {
        Self {
            state,
            rows,
            height: 300.,
            style: no_gap,
            clicks: Log::default(),
        }
    }

    fn open(self, cx: &mut TestAppContext) -> &mut VisualTestContext {
        let Setup {
            state,
            rows,
            height,
            style,
            clicks,
        } = self;
        let cx = open_window(cx, move |_, _| {
            let items: Vec<MessageScrollerItem> = rows
                .borrow()
                .iter()
                .map(|spec| row(spec, clicks.clone()))
                .collect();
            let scroller = MessageScroller::new()
                .child(style(MessageScrollerContent::new()).children(items))
                .child(MessageScrollerButton::new());
            let scroller = match &state {
                Some(state) => scroller.state(state),
                None => scroller,
            };
            div()
                .debug_selector(|| "frame".into())
                .flex()
                .flex_col()
                .w(px(300.))
                .h(px(height))
                .child(scroller)
                .into_any_element()
        });
        settle(cx);
        cx
    }
}

fn row(spec: &Spec, clicks: Log<&'static str>) -> MessageScrollerItem {
    let id = spec.id;
    MessageScrollerItem::new()
        .message_id(id)
        .scroll_anchor(spec.anchor)
        .child(
            div()
                .id(id)
                .debug_selector(move || id.into())
                .w_full()
                .h(px(spec.height))
                .on_click(move |_, _, _| clicks.borrow_mut().push(id)),
        )
}

fn new_state(
    cx: &mut TestAppContext,
    build: impl FnOnce(MessageScrollerState) -> MessageScrollerState,
) -> Entity<MessageScrollerState> {
    cx.new(|_| build(MessageScrollerState::new()))
}

/// Draws a few frames, so that the corrections of the scroller show.
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        rerender(cx);
    }
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect("element was not rendered")
}

fn wheel(cx: &mut VisualTestContext, position: Point<Pixels>, y: f32) {
    cx.simulate_event(ScrollWheelEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(y))),
        ..Default::default()
    });
    cx.run_until_parked();
    settle(cx);
}

fn visible(cx: &mut VisualTestContext, state: &Entity<MessageScrollerState>) -> Vec<SharedString> {
    cx.update(|_, cx| state.read(cx).visible_message_ids())
}

fn scrollable(
    cx: &mut VisualTestContext,
    state: &Entity<MessageScrollerState>,
) -> MessageScrollerScrollable {
    cx.update(|_, cx| state.read(cx).scrollable())
}

fn ids(ids: &[&'static str]) -> Vec<SharedString> {
    ids.iter().map(|id| SharedString::from(*id)).collect()
}

fn push(rows: &Rows, id: &'static str, anchor: bool, height: f32) {
    rows.borrow_mut().push(Spec { id, anchor, height });
}

#[gpui::test]
fn scroller_fills_its_parent(cx: &mut TestAppContext) {
    let setup = Setup {
        height: 200.,
        ..Setup::new(None, rows(10, 100.))
    };
    let cx = setup.open(cx);
    let frame = bounds(cx, "frame");
    let last = bounds(cx, "m9");
    assert_eq!(frame.size, gpui::size(px(300.), px(200.)));
    assert_eq!(last.size.width, px(300.));
    assert_eq!(last.bottom(), frame.bottom());
}

#[gpui::test]
fn content_rows_are_24px_apart(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| {
        s.default_scroll_position(MessageScrollerPosition::Start)
    });
    let setup = Setup {
        style: |content| content,
        ..Setup::new(Some(state), rows(2, 50.))
    };
    let cx = setup.open(cx);
    assert_eq!(bounds(cx, "m1").top() - bounds(cx, "m0").bottom(), px(24.));
    assert_eq!(bounds(cx, "m0").top(), bounds(cx, "frame").top());
}

#[gpui::test]
fn content_style_overrides_the_gap(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| {
        s.default_scroll_position(MessageScrollerPosition::Start)
    });
    let setup = Setup {
        style: |content| content.gap_4().p_4(),
        ..Setup::new(Some(state), rows(2, 50.))
    };
    let cx = setup.open(cx);
    assert_eq!(bounds(cx, "m1").top() - bounds(cx, "m0").bottom(), px(16.));
    assert_eq!(bounds(cx, "m0").top() - bounds(cx, "frame").top(), px(16.));
    assert_eq!(bounds(cx, "m0").size.width, px(268.));
}

#[gpui::test]
fn opens_at_the_end(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| s);
    let cx = Setup::new(Some(state.clone()), rows(10, 100.)).open(cx);
    assert_eq!(visible(cx, &state), ids(&["m7", "m8", "m9"]));
    assert!(!scrollable(cx, &state).end);
    assert!(scrollable(cx, &state).start);
}

#[gpui::test]
fn opens_at_the_start(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| {
        s.default_scroll_position(MessageScrollerPosition::Start)
    });
    let cx = Setup::new(Some(state.clone()), rows(10, 100.)).open(cx);
    assert_eq!(visible(cx, &state), ids(&["m0", "m1", "m2"]));
    assert_eq!(
        scrollable(cx, &state),
        MessageScrollerScrollable {
            start: false,
            end: true
        }
    );
}

#[gpui::test]
fn appended_anchor_settles_near_the_top(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| s);
    let transcript = rows(5, 100.);
    let cx = Setup::new(Some(state), transcript.clone()).open(cx);
    push(&transcript, "m5", true, 100.);
    settle(cx);
    assert_eq!(bounds(cx, "m5").top() - bounds(cx, "frame").top(), px(64.));
}

#[gpui::test]
fn appended_plain_row_keeps_the_view(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| s);
    let transcript = rows(5, 100.);
    let cx = Setup::new(Some(state), transcript.clone()).open(cx);
    let before = bounds(cx, "m4");
    push(&transcript, "m5", false, 100.);
    settle(cx);
    assert_eq!(bounds(cx, "m4"), before);
}

#[gpui::test]
fn auto_scroll_follows_growing_content(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| s.auto_scroll(true));
    let transcript = rows(5, 100.);
    let cx = Setup::new(Some(state), transcript.clone()).open(cx);
    push(&transcript, "m5", false, 100.);
    settle(cx);
    assert_eq!(bounds(cx, "m5").bottom(), bounds(cx, "frame").bottom());
}

#[gpui::test]
fn wheel_up_releases_follow(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| s.auto_scroll(true));
    let transcript = rows(5, 100.);
    let cx = Setup::new(Some(state), transcript.clone()).open(cx);
    let center = bounds(cx, "frame").center();
    wheel(cx, center, 50.);
    let before = bounds(cx, "m4");
    assert_eq!(before.bottom(), bounds(cx, "frame").bottom() + px(50.));
    push(&transcript, "m5", false, 100.);
    settle(cx);
    assert_eq!(bounds(cx, "m4"), before);
}

#[gpui::test]
fn wheel_inside_does_not_scroll_the_page(cx: &mut TestAppContext) {
    let page = ScrollHandle::new();
    let outer = page.clone();
    let state = new_state(cx, |s| {
        s.default_scroll_position(MessageScrollerPosition::Start)
    });
    let inner = state.clone();
    let cx = open_window(cx, move |_, _| {
        div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&outer)
            .child(
                div()
                    .debug_selector(|| "frame".into())
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(300.))
                    .h(px(200.))
                    .child(
                        MessageScroller::new().state(&inner).child(
                            MessageScrollerContent::new()
                                .child(MessageScrollerItem::new().child(div().h(px(300.)))),
                        ),
                    ),
            )
            .child(div().flex_none().h(px(1000.)))
            .into_any_element()
    });
    settle(cx);
    let center = bounds(cx, "frame").center();
    for _ in 0..3 {
        wheel(cx, center, -100.);
        assert_eq!(page.offset().y, px(0.));
    }
    assert_eq!(
        cx.update(|_, cx| state.read(cx).scrollable()),
        MessageScrollerScrollable {
            start: true,
            end: false
        }
    );
}

#[gpui::test]
fn prepended_rows_keep_the_visible_row_in_place(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| s);
    let transcript = rows(10, 100.);
    let cx = Setup::new(Some(state.clone()), transcript.clone()).open(cx);
    let before = visible(cx, &state);
    let top = bounds(cx, "m8").top();
    prepend(&transcript);
    settle(cx);
    assert_eq!(visible(cx, &state), before);
    assert_eq!(bounds(cx, "m8").top(), top);
}

#[gpui::test]
fn prepend_without_preserve_keeps_the_offset(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| s.preserve_scroll_on_prepend(false));
    let transcript = rows(10, 100.);
    let cx = Setup::new(Some(state.clone()), transcript.clone()).open(cx);
    prepend(&transcript);
    settle(cx);
    assert_eq!(visible(cx, &state), ids(&["m4", "m5", "m6"]));
}

/// Adds three rows p0, p1, p2 before the others.
fn prepend(rows: &Rows) {
    let earlier = ["p0", "p1", "p2"].map(|id| Spec {
        id,
        anchor: false,
        height: 100.,
    });
    rows.borrow_mut().splice(0..0, earlier);
}

#[gpui::test]
fn button_scrolls_to_the_end(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| {
        s.default_scroll_position(MessageScrollerPosition::Start)
    });
    let cx = Setup::new(Some(state.clone()), rows(10, 100.)).open(cx);
    let frame = bounds(cx, "frame");
    cx.simulate_click(button_center(frame), Modifiers::none());
    settle(cx);
    assert_eq!(bounds(cx, "m9").bottom(), frame.bottom());
    assert!(!scrollable(cx, &state).end);
}

#[gpui::test]
fn button_is_hidden_at_the_end(cx: &mut TestAppContext) {
    let setup = Setup::new(None, rows(10, 100.));
    let clicks = setup.clicks.clone();
    let cx = setup.open(cx);
    let frame = bounds(cx, "frame");
    cx.simulate_click(button_center(frame), Modifiers::none());
    settle(cx);
    assert_eq!(*clicks.borrow(), vec!["m9"]);
}

/// Where the button of a frame is: centered, 16px above the bottom, 28px high.
fn button_center(frame: Bounds<Pixels>) -> Point<Pixels> {
    point(frame.center().x, frame.bottom() - px(16. + 14.))
}

#[gpui::test]
fn button_is_28px_and_16px_above_the_bottom(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| {
        s.default_scroll_position(MessageScrollerPosition::Start)
    });
    let setup = Setup::new(Some(state.clone()), rows(10, 100.));
    let clicks = setup.clicks.clone();
    let cx = setup.open(cx);
    let center = button_center(bounds(cx, "frame"));
    let outside = [(0., 15.), (0., -15.), (-15., 0.), (15., 0.)];
    for (x, y) in outside {
        cx.simulate_click(center + point(px(x), px(y)), Modifiers::none());
        settle(cx);
    }
    assert_eq!(clicks.borrow().len(), 4);
    assert!(scrollable(cx, &state).end);
    cx.simulate_click(center + point(px(-13.), px(-13.)), Modifiers::none());
    settle(cx);
    assert_eq!(clicks.borrow().len(), 4);
    assert!(!scrollable(cx, &state).end);
}

#[gpui::test]
fn scroll_to_message_aligns_the_row_at_the_top(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| {
        s.default_scroll_position(MessageScrollerPosition::Start)
            .scroll_margin(px(24.))
    });
    let cx = Setup::new(Some(state.clone()), rows(10, 100.)).open(cx);
    let jumped = cx.update(|_, cx| state.update(cx, |s, cx| s.scroll_to_message("m5", cx)));
    settle(cx);
    assert!(jumped);
    assert_eq!(bounds(cx, "m5").top() - bounds(cx, "frame").top(), px(24.));
}

#[gpui::test]
fn scroll_to_unknown_message_returns_false(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| s);
    let cx = Setup::new(Some(state.clone()), rows(10, 100.)).open(cx);
    let before = bounds(cx, "m9");
    let jumped = cx.update(|_, cx| state.update(cx, |s, cx| s.scroll_to_message("missing", cx)));
    settle(cx);
    assert!(!jumped);
    assert_eq!(bounds(cx, "m9"), before);
}

#[gpui::test]
fn scroll_to_message_before_layout_is_queued(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| s);
    let queued = cx.update(|cx| state.update(cx, |s, cx| s.scroll_to_message("m5", cx)));
    assert!(queued);
    let cx = Setup::new(Some(state), rows(10, 100.)).open(cx);
    assert_eq!(bounds(cx, "m5").top(), bounds(cx, "frame").top());
}

#[gpui::test]
fn scroll_to_start_and_end(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| s);
    let early =
        cx.update(|cx| state.update(cx, |s, cx| (s.scroll_to_start(cx), s.scroll_to_end(cx))));
    assert_eq!(early, (false, false));
    let cx = Setup::new(Some(state.clone()), rows(10, 100.)).open(cx);
    let frame = bounds(cx, "frame");
    assert!(cx.update(|_, cx| state.update(cx, |s, cx| s.scroll_to_start(cx))));
    settle(cx);
    assert_eq!(bounds(cx, "m0").top(), frame.top());
    assert!(cx.update(|_, cx| state.update(cx, |s, cx| s.scroll_to_end(cx))));
    settle(cx);
    assert_eq!(bounds(cx, "m9").bottom(), frame.bottom());
}

#[gpui::test]
fn scrolling_notifies_observers(cx: &mut TestAppContext) {
    let state = new_state(cx, |s| s);
    let renders = Rc::new(Cell::new(0));
    let seen: Log<Vec<SharedString>> = Log::default();
    let (inner, counter, log) = (state.clone(), renders.clone(), seen.clone());
    let cx = open_window(cx, move |_, cx| {
        counter.set(counter.get() + 1);
        log.borrow_mut().push(inner.read(cx).visible_message_ids());
        let items = IDS[..10].iter().map(|id| {
            MessageScrollerItem::new()
                .message_id(*id)
                .child(div().h(px(100.)))
        });
        div()
            .debug_selector(|| "frame".into())
            .flex()
            .flex_col()
            .w(px(300.))
            .h(px(300.))
            .child(
                MessageScroller::new()
                    .state(&inner)
                    .child(MessageScrollerContent::new().gap_0().children(items)),
            )
            .into_any_element()
    });
    settle(cx);
    let idle = renders.get();
    cx.run_until_parked();
    assert_eq!(renders.get(), idle);
    let center = bounds(cx, "frame").center();
    cx.simulate_event(ScrollWheelEvent {
        position: center,
        delta: ScrollDelta::Pixels(point(px(0.), px(150.))),
        ..Default::default()
    });
    cx.run_until_parked();
    let last_seen = seen.borrow().last().cloned();
    assert_eq!(last_seen, Some(ids(&["m5", "m6", "m7", "m8"])));
    assert_eq!(visible(cx, &state), ids(&["m5", "m6", "m7", "m8"]));
}

#[gpui::test]
fn scroller_without_state_keeps_its_offset(cx: &mut TestAppContext) {
    let cx = Setup::new(None, rows(10, 100.)).open(cx);
    let center = bounds(cx, "frame").center();
    wheel(cx, center, 100.);
    settle(cx);
    assert_eq!(
        bounds(cx, "m9").bottom(),
        bounds(cx, "frame").bottom() + px(100.)
    );
}
