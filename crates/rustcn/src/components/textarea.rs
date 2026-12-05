//! shadcn `<Textarea>`: a multi-line text field.

use std::{ops::Range, panic::Location};

use gpui::{
    Action, App, Bounds, ClipboardItem, Context, CursorStyle, Div, ElementId, Entity,
    EntityInputHandler, EventEmitter, FocusHandle, Focusable, KeyBinding, MouseButton,
    MouseDownEvent, MouseMoveEvent, Pixels, Point, ScrollWheelEvent, SharedString, Stateful,
    StyleRefinement, UTF16Selection, Window, WrappedLine, div, point, prelude::*, px, size,
};

use crate::{
    components::{
        button::refine_style,
        input::{
            Backspace, Copy, Cut, Delete, End, FocusNext, FocusPrevious, Home, InputColors, Left,
            Paste, Right, SelectAll, SelectLeft, SelectRight, SelectToEnd, SelectToStart,
            buffer::{Buffer, utf16_to_utf8},
            colors, strip,
        },
        native_select::invalid_ring,
    },
    theme::{ActiveTheme, Theme},
};

mod lines;

use lines::{Lines, line_end, line_start, offset_in_lines, point_in_lines};

gpui::actions!(
    textarea,
    [Newline, InsertNewline, Up, Down, SelectUp, SelectDown]
);

const KEY_CONTEXT: &str = "Textarea";

/// Binds the editing keys of a focused textarea.
pub(crate) fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("enter", Newline, context),
        KeyBinding::new("shift-enter", InsertNewline, context),
        KeyBinding::new("backspace", Backspace, context),
        KeyBinding::new("delete", Delete, context),
        KeyBinding::new("left", Left, context),
        KeyBinding::new("right", Right, context),
        KeyBinding::new("shift-left", SelectLeft, context),
        KeyBinding::new("shift-right", SelectRight, context),
        KeyBinding::new("up", Up, context),
        KeyBinding::new("down", Down, context),
        KeyBinding::new("shift-up", SelectUp, context),
        KeyBinding::new("shift-down", SelectDown, context),
        KeyBinding::new("home", Home, context),
        KeyBinding::new("end", End, context),
        KeyBinding::new("shift-home", SelectToStart, context),
        KeyBinding::new("shift-end", SelectToEnd, context),
        KeyBinding::new("secondary-a", SelectAll, context),
        KeyBinding::new("secondary-c", Copy, context),
        KeyBinding::new("secondary-x", Cut, context),
        KeyBinding::new("secondary-v", Paste, context),
        KeyBinding::new("tab", FocusNext, context),
        KeyBinding::new("shift-tab", FocusPrevious, context),
    ]);
}

/// Emitted by [`TextareaState`] when the user changes the text or presses Enter to submit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextareaEvent {
    Change,
    /// Enter was pressed in a textarea with `submit_on_enter(true)`.
    Submit,
}

/// The text, selection, caret and focus of a [`Textarea`]. Create it in a view with
/// `cx.new(TextareaState::new)` to read or set the text, and subscribe to [`TextareaEvent`].
pub struct TextareaState {
    focus_handle: FocusHandle,
    buffer: Buffer,
    disabled: bool,
    submit_on_enter: bool,
    selecting: bool,
    scroll: Pixels,
    reveal_caret: bool,
    last_bounds: Option<Bounds<Pixels>>,
    last_lines: Vec<WrappedLine>,
    last_line_height: Pixels,
}

/// A multi-line text field that grows with its text. With a max height it scrolls its text
/// and keeps the caret in view. Without [`Textarea::state`] it keeps its own text, keyed by
/// its id, which defaults to the call site of [`Textarea::new`].
#[derive(IntoElement)]
pub struct Textarea {
    id: ElementId,
    state: Option<Entity<TextareaState>>,
    placeholder: SharedString,
    disabled: bool,
    invalid: bool,
    submit_on_enter: bool,
    bare: bool,
    style: StyleRefinement,
}

impl_styled!(Textarea);

impl Default for Textarea {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Textarea {
    /// An empty textarea, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            state: None,
            placeholder: SharedString::default(),
            disabled: false,
            invalid: false,
            submit_on_enter: false,
            bare: false,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id, which also keys the text of a textarea without state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// The state that holds the text, owned by your view.
    pub fn state(mut self, state: &Entity<TextareaState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// The text shown in the muted color while the textarea is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Disables the textarea: half opacity, and it takes no focus, click or key.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the textarea as invalid, like shadcn `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Makes Enter emit [`TextareaEvent::Submit`] instead of inserting a new line.
    /// Shift+Enter always inserts a new line.
    pub fn submit_on_enter(mut self, submit: bool) -> Self {
        self.submit_on_enter = submit;
        self
    }

    /// Drops the border, background, radius and ring, for a textarea inside an `InputGroup`.
    pub(crate) fn bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = self.resolve_state(window, cx);
        let focused = state.read(cx).focus_handle.is_focused(window);
        let colors = colors(focused, self.invalid, self.disabled, &theme);
        let mut root = self.base(colors, &theme).when(self.bare, strip);
        refine_style(&mut root, &self.style);
        let root = root
            .child(Lines::new(state.clone(), self.placeholder))
            .when_some(colors.ring.filter(|_| !self.bare), |root, ring| {
                root.child(invalid_ring(ring, theme.radius_lg))
            });
        if self.disabled {
            root
        } else {
            interactive(root, &state, cx)
        }
    }
}

impl Textarea {
    /// The state passed with [`Textarea::state`], or else the one kept for this id. Copies
    /// `disabled`, which the input handler of the state reads, and `submit_on_enter`.
    fn resolve_state(&self, window: &mut Window, cx: &mut App) -> Entity<TextareaState> {
        let state = self.state.clone().unwrap_or_else(|| {
            window.use_keyed_state(self.id.clone(), cx, |_, cx| TextareaState::new(cx))
        });
        let (disabled, submit_on_enter) = (self.disabled, self.submit_on_enter);
        state.update(cx, |state, _| {
            state.disabled = disabled;
            state.submit_on_enter = submit_on_enter;
        });
        state
    }

    fn base(&self, colors: InputColors, theme: &Theme) -> Stateful<Div> {
        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .min_h(px(64.))
            .px_2p5()
            .py_2()
            .border_1()
            .border_color(colors.border)
            .bg(colors.background)
            .rounded(theme.radius_lg)
            .text_size(theme.text_sm)
            .line_height(px(20.))
            .text_color(theme.foreground)
            .when(self.disabled, |root| root.opacity(0.5).cursor_not_allowed())
    }
}

/// Focus, mouse and keyboard handling of an enabled textarea.
fn interactive(root: Stateful<Div>, state: &Entity<TextareaState>, cx: &App) -> Stateful<Div> {
    let handle = state.read(cx).focus_handle.clone();
    let root = root
        .key_context(KEY_CONTEXT)
        .track_focus(&handle)
        .cursor(CursorStyle::IBeam)
        .on_action(|_: &FocusNext, window, _| window.focus_next())
        .on_action(|_: &FocusPrevious, window, _| window.focus_prev());
    let root = editing_actions(mouse_handlers(root, state, handle), state);
    line_actions(scroll_handler(root, state), state)
}

/// A wheel over a textarea whose text overflows its max height scrolls the text, not the
/// page.
fn scroll_handler(root: Stateful<Div>, state: &Entity<TextareaState>) -> Stateful<Div> {
    let state = state.clone();
    root.on_scroll_wheel(move |event, _, cx| {
        if state.update(cx, |state, cx| state.scroll_by(event, cx)) {
            cx.stop_propagation();
        }
    })
}

/// A mouse down focuses the textarea and places the caret, a drag selects, and a mouse down
/// elsewhere blurs it.
fn mouse_handlers(
    root: Stateful<Div>,
    state: &Entity<TextareaState>,
    handle: FocusHandle,
) -> Stateful<Div> {
    let (down, moved, up, up_out) = (state.clone(), state.clone(), state.clone(), state.clone());
    let focus = handle.clone();
    root.on_mouse_down(MouseButton::Left, move |event, window, cx| {
        window.focus(&focus);
        down.update(cx, |state, cx| state.mouse_down(event, cx));
    })
    .on_mouse_down_out(move |_, window, _| {
        if handle.is_focused(window) {
            window.blur();
        }
    })
    .on_mouse_move(move |event, _, cx| moved.update(cx, |state, cx| state.mouse_move(event, cx)))
    .on_mouse_up(MouseButton::Left, move |_, _, cx| {
        up.update(cx, |state, _| state.selecting = false)
    })
    .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
        up_out.update(cx, |state, _| state.selecting = false)
    })
}

/// The keys that edit the text or move the caret inside a line, and the clipboard.
fn editing_actions(root: Stateful<Div>, state: &Entity<TextareaState>) -> Stateful<Div> {
    let root = on::<Newline>(root, state, TextareaState::enter);
    let root = on::<InsertNewline>(root, state, TextareaState::insert_newline);
    let root = on::<Backspace>(root, state, |state, cx| state.edit(cx, Buffer::backspace));
    let root = on::<Delete>(root, state, |state, cx| state.edit(cx, Buffer::delete));
    let root = on::<Left>(root, state, |state, cx| state.navigate(cx, Buffer::left));
    let root = on::<Right>(root, state, |state, cx| state.navigate(cx, Buffer::right));
    let root = on::<SelectLeft>(root, state, |state, cx| {
        state.navigate(cx, Buffer::select_left)
    });
    let root = on::<SelectRight>(root, state, |state, cx| {
        state.navigate(cx, Buffer::select_right)
    });
    let root = on::<SelectAll>(root, state, |state, cx| {
        state.navigate(cx, Buffer::select_all)
    });
    let root = on::<Copy>(root, state, TextareaState::copy);
    let root = on::<Cut>(root, state, TextareaState::cut);
    on::<Paste>(root, state, TextareaState::paste)
}

/// The keys that move the caret to another line or to the start or end of its line.
fn line_actions(root: Stateful<Div>, state: &Entity<TextareaState>) -> Stateful<Div> {
    let root = on::<Up>(root, state, |state, cx| {
        state.move_vertically(true, false, cx)
    });
    let root = on::<Down>(root, state, |state, cx| {
        state.move_vertically(false, false, cx)
    });
    let root = on::<SelectUp>(root, state, |state, cx| {
        state.move_vertically(true, true, cx)
    });
    let root = on::<SelectDown>(root, state, |state, cx| {
        state.move_vertically(false, true, cx)
    });
    let root = on::<Home>(root, state, |state, cx| {
        state.navigate(cx, |buffer| {
            buffer.move_to(line_start(buffer.text(), buffer.cursor()))
        })
    });
    let root = on::<End>(root, state, |state, cx| {
        state.navigate(cx, |buffer| {
            buffer.move_to(line_end(buffer.text(), buffer.cursor()))
        })
    });
    let root = on::<SelectToStart>(root, state, |state, cx| {
        state.navigate(cx, |buffer| {
            buffer.select_to(line_start(buffer.text(), buffer.cursor()))
        })
    });
    on::<SelectToEnd>(root, state, |state, cx| {
        state.navigate(cx, |buffer| {
            buffer.select_to(line_end(buffer.text(), buffer.cursor()))
        })
    })
}

type StateAction = fn(&mut TextareaState, &mut Context<TextareaState>);

/// Runs `handler` on the state when the action `A` reaches the textarea.
fn on<A: Action>(
    root: Stateful<Div>,
    state: &Entity<TextareaState>,
    handler: StateAction,
) -> Stateful<Div> {
    let state = state.clone();
    root.on_action(move |_: &A, _, cx| state.update(cx, handler))
}

impl TextareaState {
    /// An empty state with its own focus handle, which is a tab stop.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle().tab_stop(true),
            buffer: Buffer::default(),
            disabled: false,
            submit_on_enter: false,
            selecting: false,
            scroll: px(0.),
            reveal_caret: false,
            last_bounds: None,
            last_lines: Vec::new(),
            last_line_height: px(0.),
        }
    }

    /// The current text.
    pub fn text(&self) -> SharedString {
        SharedString::from(self.buffer.text().to_owned())
    }

    /// Replaces the text and puts the caret at its end. Does not emit [`TextareaEvent::Change`].
    pub fn set_text(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.buffer.set_text(&text.into());
        cx.notify();
    }

    /// Emits [`TextareaEvent::Submit`] with `submit_on_enter`, or else inserts a new line.
    fn enter(&mut self, cx: &mut Context<Self>) {
        if self.submit_on_enter {
            cx.emit(TextareaEvent::Submit);
        } else {
            self.insert_newline(cx);
        }
    }

    fn insert_newline(&mut self, cx: &mut Context<Self>) {
        self.edit(cx, |buffer| buffer.replace(None, "\n"));
    }

    /// Applies an edit, emits [`TextareaEvent::Change`] when the text changed, and scrolls to
    /// the caret.
    fn edit(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Buffer) -> bool) {
        if edit(&mut self.buffer) {
            cx.emit(TextareaEvent::Change);
        }
        self.reveal_caret = true;
        cx.notify();
    }

    /// Moves the caret or the selection, and scrolls to the caret.
    fn navigate(&mut self, cx: &mut Context<Self>, step: impl FnOnce(&mut Buffer)) {
        step(&mut self.buffer);
        self.reveal_caret = true;
        cx.notify();
    }

    /// Scrolls the text by the wheel `event`. Returns whether the text overflows its box,
    /// so that it can scroll.
    fn scroll_by(&mut self, event: &ScrollWheelEvent, cx: &mut Context<Self>) -> bool {
        let Some(bounds) = self.last_bounds else {
            return false;
        };
        let overflow = self.content_height() - bounds.size.height;
        if overflow <= px(0.) {
            return false;
        }
        let delta = event.delta.pixel_delta(self.last_line_height).y;
        self.scroll = (self.scroll - delta).clamp(px(0.), overflow);
        self.reveal_caret = false;
        cx.notify();
        true
    }

    /// Moves the caret one row up or down, or extends the selection with `select`.
    fn move_vertically(&mut self, up: bool, select: bool, cx: &mut Context<Self>) {
        let Some(target) = self.vertical_target(up) else {
            return;
        };
        if select {
            self.navigate(cx, |buffer| buffer.select_to(target));
        } else {
            self.navigate(cx, |buffer| buffer.move_to(target));
        }
    }

    /// The offset at the caret's x one row above or below the caret: the start of the text
    /// above the first row, the end of the text below the last one. `None` before the first
    /// paint.
    fn vertical_target(&self, up: bool) -> Option<usize> {
        let bounds = self.last_bounds?;
        let caret = self.point_for_offset(self.buffer.cursor())?;
        let line_height = self.last_line_height;
        let y = if up {
            caret.y - line_height / 2.
        } else {
            caret.y + line_height * 1.5
        };
        let bottom = bounds.top() + self.content_height();
        Some(if y < bounds.top() {
            0
        } else if y >= bottom {
            self.buffer.text().len()
        } else {
            self.offset_for_point(point(caret.x, y))
        })
    }

    /// The height of every row of the last paint.
    fn content_height(&self) -> Pixels {
        self.last_lines
            .iter()
            .map(|line| line.size(self.last_line_height).height)
            .fold(px(0.), |sum, height| sum + height)
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = self.copyable_selection() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    fn cut(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = self.copyable_selection() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            self.edit(cx, |buffer| buffer.replace(None, ""));
        }
    }

    fn paste(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let text = text.replace("\r\n", "\n").replace('\r', "\n");
            self.edit(cx, |buffer| buffer.replace(None, &text));
        }
    }

    /// The selected text, unless it is empty.
    fn copyable_selection(&self) -> Option<String> {
        let text = self.buffer.selected_text();
        (!text.is_empty()).then(|| text.to_owned())
    }

    /// A click places the caret, a double click selects the word under the pointer, and a
    /// triple click selects its line, like a native text view.
    fn mouse_down(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        let offset = self.offset_for_point(event.position);
        self.selecting = event.click_count < 2;
        match event.click_count {
            0 | 1 => self.place_caret(offset, event.modifiers.shift, cx),
            2 => self.navigate(cx, |buffer| buffer.select_word(offset)),
            _ => self.navigate(cx, |buffer| {
                let text = buffer.text();
                buffer.select_range(line_start(text, offset)..line_end(text, offset))
            }),
        }
    }

    /// Moves the caret to `offset`, or extends the selection to it with `extend`.
    fn place_caret(&mut self, offset: usize, extend: bool, cx: &mut Context<Self>) {
        if extend {
            self.navigate(cx, |buffer| buffer.select_to(offset));
        } else {
            self.navigate(cx, |buffer| buffer.move_to(offset));
        }
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if self.selecting {
            let offset = self.offset_for_point(event.position);
            self.navigate(cx, |buffer| buffer.select_to(offset));
        }
    }

    /// The text offset of the character boundary nearest to the window point `point`, on the
    /// row under it. 0 before the first paint and for an empty text.
    fn offset_for_point(&self, point: Point<Pixels>) -> usize {
        let Some(bounds) = self.last_bounds else {
            return 0;
        };
        if self.buffer.text().is_empty() {
            return 0;
        }
        let local = point - bounds.origin;
        offset_in_lines(&self.last_lines, self.last_line_height, local)
    }

    /// The window point of the top of the caret at the text offset `offset`, after the last
    /// paint.
    fn point_for_offset(&self, offset: usize) -> Option<Point<Pixels>> {
        let bounds = self.last_bounds?;
        let local = point_in_lines(&self.last_lines, self.last_line_height, offset)?;
        Some(bounds.origin + local)
    }
}

impl EventEmitter<TextareaEvent> for TextareaState {}

impl Focusable for TextareaState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for TextareaState {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.buffer.range_from_utf16(&range_utf16);
        actual_range.replace(self.buffer.range_to_utf16(&range));
        Some(self.buffer.text()[range].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.buffer.range_to_utf16(&self.buffer.selected()),
            reversed: self.buffer.reversed(),
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.buffer
            .marked()
            .map(|range| self.buffer.range_to_utf16(&range))
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.buffer.unmark();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16.map(|range| self.buffer.range_from_utf16(&range));
        self.edit(cx, |buffer| buffer.replace(range, text));
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text: &str,
        selected_utf16: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16.map(|range| self.buffer.range_from_utf16(&range));
        let selected = selected_utf16
            .map(|range| utf16_to_utf8(text, range.start)..utf16_to_utf8(text, range.end));
        self.edit(cx, |buffer| buffer.replace_and_mark(range, text, selected));
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.buffer.range_from_utf16(&range_utf16);
        let start = self.point_for_offset(range.start)?;
        let end = self.point_for_offset(range.end)?;
        let right = if end.y == start.y {
            end.x
        } else {
            start.x + px(1.)
        };
        Some(Bounds::new(
            start,
            size(right - start.x, self.last_line_height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        self.last_bounds?;
        let offset = self.offset_for_point(point);
        Some(self.buffer.offset_to_utf16(offset))
    }
}

#[cfg(test)]
mod tests {
    use gpui::Styled;

    use super::*;

    #[test]
    fn setters_store_values() {
        let textarea = Textarea::new()
            .id("message")
            .placeholder("Message")
            .disabled(true)
            .invalid(true)
            .submit_on_enter(true)
            .max_w(px(320.));
        assert_eq!(textarea.id, ElementId::Name("message".into()));
        assert_eq!(textarea.placeholder, SharedString::from("Message"));
        assert!(textarea.disabled);
        assert!(textarea.invalid);
        assert!(textarea.submit_on_enter);
        assert!(textarea.style.max_size.width.is_some());
    }

    #[test]
    fn defaults() {
        let textarea = Textarea::new();
        assert!(textarea.state.is_none());
        assert_eq!(textarea.placeholder, SharedString::default());
        assert!(!textarea.disabled);
        assert!(!textarea.invalid);
        assert!(!textarea.submit_on_enter);
        assert!(!textarea.bare);
    }

    #[test]
    fn bare_setter_is_stored() {
        assert!(Textarea::new().bare(true).bare);
    }
}
