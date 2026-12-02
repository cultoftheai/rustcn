//! shadcn `<MessageScroller>` and its parts: a chat transcript that anchors new turns, opens
//! saved threads, follows streamed replies, keeps its place when history loads above, and jumps
//! to any message.

use std::panic::Location;

use gpui::{
    AnyElement, App, Bounds, Context, Div, ElementId, Entity, Hsla, Pixels, ScrollHandle,
    SharedString, Stateful, StyleRefinement, Visibility, Window, div, point, prelude::*, px,
};

use crate::{
    icon::{Icon, IconName},
    theme::{ActiveTheme, Theme},
};

mod position;

use position::{
    Row, RowChange, anchor_scroll_top, at_end, current_anchor, message_scroll_top,
    opening_scroll_top, preserved_scroll_top, row_change, spacer_height, visible_ids,
};

/// Where a transcript opens (shadcn `defaultScrollPosition`).
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageScrollerPosition {
    /// At the first row.
    Start,
    /// At the bottom.
    #[default]
    End,
    /// At the last anchored row, with a peek of the row above it; at the bottom when there is
    /// no anchor or the last turn fits.
    LastAnchor,
}

/// The edges the viewport can still scroll toward (shadcn `useMessageScrollerScrollable`).
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MessageScrollerScrollable {
    /// Content is hidden above the viewport.
    pub start: bool,
    /// Content is hidden below the viewport, and the view does not follow it.
    pub end: bool,
}

/// The scroll state and behavior of a transcript (shadcn `MessageScrollerProvider` and its
/// hooks). Create it in the view that shows the transcript and pass it to
/// [`MessageScroller::state`]; its methods move the view from any control.
pub struct MessageScrollerState {
    handle: ScrollHandle,
    auto_scroll: bool,
    default_scroll_position: MessageScrollerPosition,
    scroll_margin: Pixels,
    scroll_previous_item_peek: Pixels,
    preserve_scroll_on_prepend: bool,
    keys: Vec<Option<SharedString>>,
    rows: Vec<Row>,
    viewport: Pixels,
    content: Pixels,
    max_scroll: Pixels,
    spacer: Pixels,
    opened: bool,
    following: bool,
    anchor: Option<ActiveAnchor>,
    first_visible: Option<(SharedString, Pixels)>,
    queued: Option<SharedString>,
    scrollable: MessageScrollerScrollable,
    current_anchor: Option<SharedString>,
    visible_ids: Vec<SharedString>,
}

/// A child of a [`MessageScroller`].
pub enum MessageScrollerChild {
    Content(Box<MessageScrollerContent>),
    Button(MessageScrollerButton),
}

/// The frame of a transcript and its scroll viewport (shadcn `MessageScroller` and
/// `MessageScrollerViewport`). It fills its parent, so place it in a box of a known height.
#[derive(IntoElement)]
pub struct MessageScroller {
    id: ElementId,
    state: Option<Entity<MessageScrollerState>>,
    style: StyleRefinement,
    content: Option<MessageScrollerContent>,
    buttons: Vec<MessageScrollerButton>,
}

/// The column of transcript rows, 24px apart.
#[derive(Default)]
pub struct MessageScrollerContent {
    style: StyleRefinement,
    items: Vec<MessageScrollerItem>,
}

/// One transcript row: a message, a marker, a typing row. Give it a `message_id` to jump to it
/// and track it, and `scroll_anchor` when it starts a turn.
#[derive(Default)]
pub struct MessageScrollerItem {
    message_id: Option<SharedString>,
    scroll_anchor: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The round button, centered at the bottom of the frame, that scrolls to the latest message.
/// It shows only while content is hidden below.
pub struct MessageScrollerButton {
    id: ElementId,
}

/// The anchored row of the last appended turn, and the scroll position that shows it.
#[derive(Clone, Debug, PartialEq)]
struct ActiveAnchor {
    key: Option<SharedString>,
    index: usize,
    target: Pixels,
}

/// What a layout measured: the rows, the viewport height and the content height.
struct Frame {
    rows: Vec<Row>,
    viewport: Pixels,
    content: Pixels,
}

/// The values a view can read, compared after each layout to notify only on a change.
#[derive(Clone, PartialEq)]
struct Observed {
    scrollable: MessageScrollerScrollable,
    current_anchor: Option<SharedString>,
    visible_ids: Vec<SharedString>,
    opened: bool,
}

/// Colors of the scroll button.
#[derive(Debug, PartialEq)]
struct ButtonColors {
    background: Hsla,
    border: Hsla,
    foreground: Hsla,
    hover_background: Hsla,
}

impl_styled!(MessageScroller, MessageScrollerContent, MessageScrollerItem);
impl_parent_element!(MessageScrollerItem);

impl From<MessageScrollerContent> for MessageScrollerChild {
    fn from(content: MessageScrollerContent) -> Self {
        Self::Content(Box::new(content))
    }
}

impl From<MessageScrollerButton> for MessageScrollerChild {
    fn from(button: MessageScrollerButton) -> Self {
        Self::Button(button)
    }
}

impl Default for MessageScrollerState {
    fn default() -> Self {
        Self::new()
    }
}

impl MessageScrollerState {
    /// Creates a state with the shadcn defaults: no auto-scroll, opening at the end, no margin,
    /// a 64px peek and history prepends that keep the view in place.
    pub fn new() -> Self {
        Self {
            handle: ScrollHandle::new(),
            auto_scroll: false,
            default_scroll_position: MessageScrollerPosition::End,
            scroll_margin: px(0.),
            scroll_previous_item_peek: px(64.),
            preserve_scroll_on_prepend: true,
            keys: Vec::new(),
            rows: Vec::new(),
            viewport: px(0.),
            content: px(0.),
            max_scroll: px(0.),
            spacer: px(0.),
            opened: false,
            following: false,
            anchor: None,
            first_visible: None,
            queued: None,
            scrollable: MessageScrollerScrollable::default(),
            current_anchor: None,
            visible_ids: Vec::new(),
        }
    }

    /// Keeps the view at the bottom while the reader is there and the content grows.
    pub fn auto_scroll(mut self, auto_scroll: bool) -> Self {
        self.auto_scroll = auto_scroll;
        self
    }

    /// Sets where the transcript opens.
    pub fn default_scroll_position(mut self, position: MessageScrollerPosition) -> Self {
        self.default_scroll_position = position;
        self
    }

    /// Sets the space above every row the view aligns at the top.
    pub fn scroll_margin(mut self, margin: Pixels) -> Self {
        self.scroll_margin = margin;
        self
    }

    /// Sets how much of the previous row stays visible above a new anchored turn.
    pub fn scroll_previous_item_peek(mut self, peek: Pixels) -> Self {
        self.scroll_previous_item_peek = peek;
        self
    }

    /// Keeps the first visible row in place when rows are added above it.
    pub fn preserve_scroll_on_prepend(mut self, preserve: bool) -> Self {
        self.preserve_scroll_on_prepend = preserve;
        self
    }

    /// Changes the peek of the previous row for the next anchored turns.
    pub fn set_scroll_previous_item_peek(&mut self, peek: Pixels, cx: &mut Context<Self>) {
        self.scroll_previous_item_peek = peek;
        cx.notify();
    }

    /// Scrolls so that the row with `message_id` sits `scroll_margin` below the top, and stops
    /// following the content. Before the first layout the jump is queued. Returns false when
    /// no row has the id.
    pub fn scroll_to_message(
        &mut self,
        message_id: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> bool {
        let message_id = message_id.into();
        if !self.opened {
            self.queued = Some(message_id);
            cx.notify();
            return true;
        }
        let Some(row) = self.row(&message_id) else {
            return false;
        };
        let top = message_scroll_top(row.top, self.scroll_margin, self.max_scroll);
        self.following = false;
        self.scroll_to(top);
        cx.notify();
        true
    }

    /// Scrolls to the first row and stops following the content. Returns false before the
    /// first layout.
    pub fn scroll_to_start(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.opened {
            return false;
        }
        self.following = false;
        self.scroll_to(px(0.));
        cx.notify();
        true
    }

    /// Scrolls to the bottom and, with auto-scroll, follows the content again. Returns false
    /// before the first layout.
    pub fn scroll_to_end(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.opened {
            return false;
        }
        self.anchor = None;
        self.spacer = px(0.);
        self.following = self.auto_scroll;
        self.scroll_to((self.content - self.viewport).max(px(0.)));
        cx.notify();
        true
    }

    /// The edges the viewport can still scroll toward.
    pub fn scrollable(&self) -> MessageScrollerScrollable {
        self.scrollable
    }

    /// The id of the current turn: the last anchored row at or above the reading line.
    pub fn current_anchor_id(&self) -> Option<SharedString> {
        self.current_anchor.clone()
    }

    /// The ids of the rows in the viewport, in order.
    pub fn visible_message_ids(&self) -> Vec<SharedString> {
        self.visible_ids.clone()
    }

    /// The scroll position, positive from the top.
    fn scroll_top(&self) -> Pixels {
        -self.handle.offset().y
    }

    /// Sets the scroll position, which the next frame shows.
    fn scroll_to(&self, top: Pixels) {
        let offset = self.handle.offset();
        self.handle.set_offset(point(offset.x, -top));
    }

    /// The last measured row with `key`.
    fn row(&self, key: &SharedString) -> Option<&Row> {
        self.rows.iter().find(|row| row.key.as_ref() == Some(key))
    }

    /// Whether the viewport waits for its opening position and is not painted yet.
    fn pending(&self, has_rows: bool) -> bool {
        pending(self.opened, self.default_scroll_position, has_rows)
    }

    /// A wheel event in the viewport: scrolling toward the top stops following; scrolling that
    /// ends at the bottom follows again.
    fn wheel(&mut self, delta_y: Pixels) {
        if delta_y > px(0.) {
            self.following = false;
        } else if delta_y < px(0.) {
            let top = (self.scroll_top() - delta_y).clamp(px(0.), self.max_scroll);
            self.following = self.auto_scroll && at_end(top, self.max_scroll);
        }
    }

    /// Applies at most one scroll correction after a layout and records what it measured.
    /// Returns whether the scroll position changed.
    fn after_layout(&mut self, frame: Frame, cx: &mut Context<Self>) -> bool {
        let before = self.observed();
        let spacer_before = self.spacer;
        let current = self.scroll_top();
        let keys: Vec<Option<SharedString>> =
            frame.rows.iter().map(|row| row.key.clone()).collect();
        let mut top = if self.opened {
            self.apply_row_change(&frame, &keys)
        } else {
            self.open(&frame)
        }
        .unwrap_or(current);
        self.update_spacer(&frame);
        self.max_scroll = (frame.content + self.spacer - frame.viewport).max(px(0.));
        if self.auto_scroll
            && self.following
            && self.anchor.is_none()
            && !at_end(top, self.max_scroll)
        {
            top = self.max_scroll;
        }
        self.record(frame, keys, top);
        let corrected = top != current;
        if corrected {
            self.scroll_to(top);
        }
        if self.observed() != before || (self.spacer - spacer_before).abs() > px(0.5) {
            notify_after_draw(cx);
        }
        corrected
    }

    /// The opening position of the first layout with rows, then the queued jump.
    fn open(&mut self, frame: &Frame) -> Option<Pixels> {
        if frame.rows.is_empty() || frame.viewport <= px(0.) {
            return None;
        }
        let mut top = opening_scroll_top(
            self.default_scroll_position,
            &frame.rows,
            frame.viewport,
            frame.content,
            self.scroll_margin,
            self.scroll_previous_item_peek,
        );
        let end = (frame.content - frame.viewport).max(px(0.));
        self.opened = true;
        self.following = self.auto_scroll && at_end(top, end);
        if let Some(key) = self.queued.take()
            && let Some(row) = frame.rows.iter().find(|row| row.key.as_ref() == Some(&key))
        {
            top = message_scroll_top(row.top, self.scroll_margin, end);
            self.following = false;
        }
        Some(top)
    }

    /// The scroll position that the change of rows since the last layout asks for.
    fn apply_row_change(&mut self, frame: &Frame, keys: &[Option<SharedString>]) -> Option<Pixels> {
        match row_change(&self.keys, keys) {
            RowChange::Appended(first) => self.anchor_appended(frame, first),
            RowChange::Prepended(_) if self.preserve_scroll_on_prepend => {
                let (key, top_in_viewport) = self.first_visible.clone()?;
                let row = frame
                    .rows
                    .iter()
                    .find(|row| row.key.as_ref() == Some(&key))?;
                Some(preserved_scroll_top(top_in_viewport, row.top))
            }
            RowChange::Other => {
                if self
                    .anchor
                    .as_ref()
                    .is_some_and(|anchor| anchor_is_gone(anchor, keys))
                {
                    self.anchor = None;
                }
                None
            }
            _ => None,
        }
    }

    /// Makes the last anchored row among the appended ones the active anchor and scrolls to it.
    fn anchor_appended(&mut self, frame: &Frame, first: usize) -> Option<Pixels> {
        let (index, row) = frame
            .rows
            .iter()
            .enumerate()
            .skip(first)
            .rfind(|(_, row)| row.anchor)?;
        let target = anchor_scroll_top(row.top, self.scroll_margin, self.scroll_previous_item_peek);
        self.anchor = Some(ActiveAnchor {
            key: row.key.clone(),
            index,
            target,
        });
        self.following = self.auto_scroll;
        Some(target)
    }

    /// The room after the content that the active anchor needs; the anchor is dropped once
    /// the content fills the view below it.
    fn update_spacer(&mut self, frame: &Frame) {
        self.spacer = self.anchor.as_ref().map_or(px(0.), |anchor| {
            spacer_height(anchor.target, frame.viewport, frame.content)
        });
        if self.spacer <= px(0.) {
            self.anchor = None;
        }
    }

    /// Stores the layout and the values views read.
    fn record(&mut self, frame: Frame, keys: Vec<Option<SharedString>>, top: Pixels) {
        self.first_visible = frame
            .rows
            .iter()
            .find(|row| row.key.is_some() && row.bottom > top)
            .and_then(|row| row.key.clone().map(|key| (key, row.top - top)));
        self.scrollable = position::scrollable(top, self.max_scroll, self.following);
        self.current_anchor = current_anchor(&frame.rows, top, self.scroll_margin, frame.viewport);
        self.visible_ids = visible_ids(&frame.rows, top, frame.viewport);
        self.keys = keys;
        self.rows = frame.rows;
        self.viewport = frame.viewport;
        self.content = frame.content;
    }

    fn observed(&self) -> Observed {
        Observed {
            scrollable: self.scrollable,
            current_anchor: self.current_anchor.clone(),
            visible_ids: self.visible_ids.clone(),
            opened: self.opened,
        }
    }
}

impl Default for MessageScroller {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl MessageScroller {
    /// Creates an empty scroller, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            state: None,
            style: StyleRefinement::default(),
            content: None,
            buttons: Vec::new(),
        }
    }

    /// Overrides the element id, which keys the state of a scroller without [`Self::state`].
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Uses the scroll state of the caller's view. Without it the scroller keeps a state with
    /// the defaults itself.
    pub fn state(mut self, state: &Entity<MessageScrollerState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// Sets the content (a scroller has one) or adds a scroll button.
    pub fn child(mut self, child: impl Into<MessageScrollerChild>) -> Self {
        match child.into() {
            MessageScrollerChild::Content(content) => self.content = Some(*content),
            MessageScrollerChild::Button(button) => self.buttons.push(button),
        }
        self
    }

    /// Sets the content or adds scroll buttons.
    pub fn children(
        self,
        children: impl IntoIterator<Item = impl Into<MessageScrollerChild>>,
    ) -> Self {
        children.into_iter().fold(self, Self::child)
    }
}

impl MessageScrollerContent {
    /// Creates an empty content.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a row.
    pub fn child(mut self, item: MessageScrollerItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds rows.
    pub fn children(mut self, items: impl IntoIterator<Item = MessageScrollerItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl MessageScrollerItem {
    /// Creates an empty row without id that is not an anchor.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the id that jumps and visibility tracking use.
    pub fn message_id(mut self, message_id: impl Into<SharedString>) -> Self {
        self.message_id = Some(message_id.into());
        self
    }

    /// Marks the row as the start of a turn.
    pub fn scroll_anchor(mut self, scroll_anchor: bool) -> Self {
        self.scroll_anchor = scroll_anchor;
        self
    }
}

impl Default for MessageScrollerButton {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl MessageScrollerButton {
    /// Creates the button, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl RenderOnce for MessageScroller {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.clone().unwrap_or_else(|| {
            window.use_keyed_state(self.id.clone(), cx, |_, _| MessageScrollerState::new())
        });
        let mut root = frame();
        root.style().refine(&self.style);
        let show_buttons = state.read(cx).scrollable.end;
        let theme = cx.theme();
        let buttons: Vec<Div> = self
            .buttons
            .into_iter()
            .filter(|_| show_buttons)
            .map(|button| button_row(button.render(&state, theme)))
            .collect();
        root.child(viewport(&self.id, self.content, &state, cx))
            .children(buttons)
    }
}

impl MessageScrollerContent {
    /// The column of rows, at least as high as the viewport, that reports its rows to the
    /// state after each layout.
    fn render(self, state: &Entity<MessageScrollerState>, cx: &App) -> Div {
        let state_value = state.read(cx);
        let handle = state_value.handle.clone();
        let mut content = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap_6()
            .min_h(state_value.viewport);
        content.style().refine(&self.style);
        let meta: Vec<(Option<SharedString>, bool)> = self
            .items
            .iter()
            .map(|item| (item.message_id.clone(), item.scroll_anchor))
            .collect();
        let state = state.clone();
        content
            .on_children_prepainted(move |bounds, window, cx| {
                let Some(frame) = measure(&meta, &bounds, &handle) else {
                    return;
                };
                if state.update(cx, |state, cx| state.after_layout(frame, cx)) {
                    window.request_animation_frame();
                }
            })
            .children(self.items.into_iter().map(MessageScrollerItem::render))
    }
}

impl MessageScrollerItem {
    /// A row that keeps its height and can shrink in width.
    fn render(self) -> Div {
        let mut item = div().min_w_0().flex_none();
        item.style().refine(&self.style);
        item.children(self.children)
    }
}

impl MessageScrollerButton {
    /// The 28px square button with the arrow that scrolls to the end.
    fn render(self, state: &Entity<MessageScrollerState>, theme: &Theme) -> Stateful<Div> {
        let colors = button_colors(theme);
        let state = state.clone();
        div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .size(px(28.))
            .rounded(theme.radius_md)
            .border_1()
            .border_color(colors.border)
            .bg(colors.background)
            .text_color(colors.foreground)
            .cursor_pointer()
            .block_mouse_except_scroll()
            .hover(move |style| style.bg(colors.hover_background))
            .on_click(move |_, _, cx| {
                state.update(cx, |state, cx| state.scroll_to_end(cx));
            })
            .child(Icon::new(IconName::ArrowDown))
    }
}

/// Notifies the views that read the state once the current frame is drawn: a notification
/// during a draw does not draw the window again.
fn notify_after_draw(cx: &mut Context<MessageScrollerState>) {
    let state = cx.entity();
    cx.defer(move |cx| state.update(cx, |_, cx| cx.notify()));
}

/// The frame: a clipped column that fills its parent.
fn frame() -> Div {
    div()
        .relative()
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .overflow_hidden()
}

/// The scroll viewport with the content and, while an anchored turn needs room, the spacer.
/// It is not painted until its opening position is applied, and keeps every vertical wheel
/// event from the page behind it.
fn viewport(
    id: &ElementId,
    content: Option<MessageScrollerContent>,
    state: &Entity<MessageScrollerState>,
    cx: &App,
) -> Stateful<Div> {
    let state_value = state.read(cx);
    let has_rows = content
        .as_ref()
        .is_some_and(|content| !content.items.is_empty());
    let spacer = state_value.spacer;
    let mut viewport = div()
        .id(ElementId::NamedChild(
            Box::new(id.clone()),
            "viewport".into(),
        ))
        .size_full()
        .min_h_0()
        .min_w_0()
        .flex()
        .flex_col()
        .track_scroll(&state_value.handle)
        .overflow_y_scroll();
    if state_value.pending(has_rows) {
        viewport.style().visibility = Some(Visibility::Hidden);
    }
    let wheel_state = state.clone();
    viewport
        .on_scroll_wheel(move |event, window, cx| {
            let delta = event.delta.pixel_delta(window.line_height());
            if delta.y != px(0.) {
                wheel_state.update(cx, |state, _| state.wheel(delta.y));
                cx.stop_propagation();
            }
        })
        .children(content.map(|content| content.render(state, cx)))
        .when(spacer > px(0.), |viewport| {
            viewport.child(div().flex_none().h(spacer))
        })
}

/// The full-width row 16px above the bottom that centers a scroll button.
fn button_row(button: Stateful<Div>) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_4()
        .flex()
        .justify_center()
        .child(button)
}

/// What the last layout measured, from the window bounds of the rows and the scroll handle of
/// the viewport. None before the viewport has laid out its content.
fn measure(
    meta: &[(Option<SharedString>, bool)],
    bounds: &[Bounds<Pixels>],
    handle: &ScrollHandle,
) -> Option<Frame> {
    let content = handle.bounds_for_item(0)?;
    let origin = content.top() + handle.offset().y;
    let rows = meta
        .iter()
        .zip(bounds)
        .map(|((key, anchor), bounds)| Row {
            key: key.clone(),
            anchor: *anchor,
            top: bounds.top() - origin,
            bottom: bounds.bottom() - origin,
        })
        .collect();
    Some(Frame {
        rows,
        viewport: handle.bounds().size.height,
        content: content.size.height,
    })
}

/// Whether the active anchor's row is no longer in the transcript.
fn anchor_is_gone(anchor: &ActiveAnchor, keys: &[Option<SharedString>]) -> bool {
    match &anchor.key {
        Some(key) => !keys.iter().any(|row| row.as_ref() == Some(key)),
        None => anchor.index >= keys.len(),
    }
}

/// Whether the viewport waits for its opening position: `End` and `LastAnchor` hide it until
/// the first layout with rows.
fn pending(opened: bool, position: MessageScrollerPosition, has_rows: bool) -> bool {
    !opened && has_rows && position != MessageScrollerPosition::Start
}

/// The secondary icon button restyled by shadcn: the background color under a border, muted
/// on hover.
fn button_colors(theme: &Theme) -> ButtonColors {
    ButtonColors {
        background: theme.background,
        border: theme.border,
        foreground: theme.foreground,
        hover_background: theme.muted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_defaults() {
        let state = MessageScrollerState::new();
        assert!(!state.auto_scroll);
        assert_eq!(state.default_scroll_position, MessageScrollerPosition::End);
        assert_eq!(state.scroll_margin, px(0.));
        assert_eq!(state.scroll_previous_item_peek, px(64.));
        assert!(state.preserve_scroll_on_prepend);
        assert_eq!(state.scrollable(), MessageScrollerScrollable::default());
        assert_eq!(state.current_anchor_id(), None);
        assert!(state.visible_message_ids().is_empty());
        assert!(!MessageScrollerState::default().auto_scroll);
    }

    #[test]
    fn state_setters_store_values() {
        let state = MessageScrollerState::new()
            .auto_scroll(true)
            .default_scroll_position(MessageScrollerPosition::LastAnchor)
            .scroll_margin(px(24.))
            .scroll_previous_item_peek(px(96.))
            .preserve_scroll_on_prepend(false);
        assert!(state.auto_scroll);
        assert_eq!(
            state.default_scroll_position,
            MessageScrollerPosition::LastAnchor
        );
        assert_eq!(state.scroll_margin, px(24.));
        assert_eq!(state.scroll_previous_item_peek, px(96.));
        assert!(!state.preserve_scroll_on_prepend);
    }

    #[test]
    fn item_setters_store_values() {
        let item = MessageScrollerItem::new();
        assert_eq!(item.message_id, None);
        assert!(!item.scroll_anchor);
        assert!(item.children.is_empty());
        let item = MessageScrollerItem::new()
            .message_id("m1")
            .scroll_anchor(true)
            .child("Hello");
        assert_eq!(item.message_id, Some("m1".into()));
        assert!(item.scroll_anchor);
        assert_eq!(item.children.len(), 1);
    }

    #[test]
    fn content_and_buttons_are_typed_children() {
        let content = MessageScrollerContent::new()
            .child(MessageScrollerItem::new())
            .children([MessageScrollerItem::new(), MessageScrollerItem::new()]);
        assert_eq!(content.items.len(), 3);
        let scroller = MessageScroller::new()
            .id("chat")
            .child(content)
            .children([MessageScrollerButton::new().id("end")]);
        assert_eq!(scroller.id, ElementId::Name("chat".into()));
        assert_eq!(scroller.content.map(|content| content.items.len()), Some(3));
        assert_eq!(scroller.buttons.len(), 1);
        assert_eq!(scroller.buttons[0].id, ElementId::Name("end".into()));
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = MessageScroller::new();
        let second = MessageScroller::new();
        assert_ne!(first.id, second.id);
        assert_ne!(
            MessageScrollerButton::new().id,
            MessageScrollerButton::new().id
        );
    }

    #[test]
    fn viewport_is_pending_until_opened() {
        use MessageScrollerPosition::*;
        assert!(pending(false, End, true));
        assert!(pending(false, LastAnchor, true));
        assert!(!pending(false, Start, true));
        assert!(!pending(false, End, false));
        assert!(!pending(true, End, true));
    }

    #[test]
    fn button_colors_use_theme_tokens() {
        for theme in [Theme::light(), Theme::dark()] {
            assert_eq!(
                button_colors(&theme),
                ButtonColors {
                    background: theme.background,
                    border: theme.border,
                    foreground: theme.foreground,
                    hover_background: theme.muted,
                }
            );
        }
    }

    #[test]
    fn anchor_is_gone_when_its_row_is_removed() {
        let anchor = ActiveAnchor {
            key: Some("b".into()),
            index: 1,
            target: px(0.),
        };
        assert!(!anchor_is_gone(
            &anchor,
            &[Some("a".into()), Some("b".into())]
        ));
        assert!(anchor_is_gone(&anchor, &[Some("a".into())]));
        let unkeyed = ActiveAnchor {
            key: None,
            ..anchor
        };
        assert!(!anchor_is_gone(&unkeyed, &[None, None]));
        assert!(anchor_is_gone(&unkeyed, &[None]));
    }
}
