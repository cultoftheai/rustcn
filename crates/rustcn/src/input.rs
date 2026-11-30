//! shadcn `<Input>`: a single-line text field with IME support.

use std::ops::Range;

use gpui::{
    App, Bounds, Context, CursorStyle, Div, Element, ElementId, ElementInputHandler, Entity,
    EntityInputHandler, EventEmitter, FocusHandle, Focusable, GlobalElementId, InspectorElementId,
    KeyBinding, LayoutId, MouseButton, MouseDownEvent, PaintQuad, Pixels, Point, ShapedLine,
    SharedString, Style, StyleRefinement, TextRun, UTF16Selection, Window, actions, div, fill,
    point, prelude::*, px, relative, size,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::theme::ActiveTheme;

actions!(
    input,
    [
        Backspace, Delete, Left, Right, Home, End, SelectAll, Paste, Enter
    ]
);

const KEY_CONTEXT: &str = "Input";

/// Binds the editing keys inside the `Input` key context.
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, Some(KEY_CONTEXT)),
        KeyBinding::new("delete", Delete, Some(KEY_CONTEXT)),
        KeyBinding::new("left", Left, Some(KEY_CONTEXT)),
        KeyBinding::new("right", Right, Some(KEY_CONTEXT)),
        KeyBinding::new("home", Home, Some(KEY_CONTEXT)),
        KeyBinding::new("end", End, Some(KEY_CONTEXT)),
        KeyBinding::new("secondary-a", SelectAll, Some(KEY_CONTEXT)),
        KeyBinding::new("secondary-v", Paste, Some(KEY_CONTEXT)),
        KeyBinding::new("enter", Enter, Some(KEY_CONTEXT)),
    ]);
}

/// Events emitted by [`InputState`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputEvent {
    /// The text was edited by the user.
    Change(SharedString),
    /// Enter was pressed.
    Submit(SharedString),
}

/// Text, caret and selection of an [`Input`]. Create it once with
/// `cx.new(|cx| InputState::new(window, cx))` and keep the entity in your view.
pub struct InputState {
    focus_handle: FocusHandle,
    text: SharedString,
    selected_range: Range<usize>,
    marked_range: Option<Range<usize>>,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
}

impl EventEmitter<InputEvent> for InputState {}

impl Focusable for InputState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl InputState {
    /// Creates an empty input state.
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            text: SharedString::default(),
            selected_range: 0..0,
            marked_range: None,
            last_layout: None,
            last_bounds: None,
        }
    }

    /// The current text.
    pub fn text(&self) -> SharedString {
        self.text.clone()
    }

    /// Replaces the text and moves the caret to its end without emitting [`InputEvent::Change`].
    pub fn set_text(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.text = text.into();
        self.marked_range = None;
        self.move_to(self.text.len(), cx);
    }

    /// Empties the text.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set_text("", cx);
    }

    fn cursor(&self) -> usize {
        self.selected_range.end
    }

    fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        cx.notify();
    }

    fn select_to_if_empty(&mut self, offset: usize) {
        if self.selected_range.is_empty() {
            let cursor = self.cursor();
            self.selected_range = offset.min(cursor)..offset.max(cursor);
        }
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to_if_empty(self.previous_boundary(self.cursor()));
        self.replace_text_in_range(None, "", window, cx);
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to_if_empty(self.next_boundary(self.cursor()));
        self.replace_text_in_range(None, "", window, cx);
    }

    fn left(&mut self, _: &Left, _: &mut Window, cx: &mut Context<Self>) {
        let offset = if self.selected_range.is_empty() {
            self.previous_boundary(self.cursor())
        } else {
            self.selected_range.start
        };
        self.move_to(offset, cx);
    }

    fn right(&mut self, _: &Right, _: &mut Window, cx: &mut Context<Self>) {
        let offset = if self.selected_range.is_empty() {
            self.next_boundary(self.cursor())
        } else {
            self.selected_range.end
        };
        self.move_to(offset, cx);
    }

    fn home(&mut self, _: &Home, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, cx);
    }

    fn end(&mut self, _: &End, _: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.text.len(), cx);
    }

    fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        self.selected_range = 0..self.text.len();
        cx.notify();
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.replace_text_in_range(None, &text.replace('\n', " "), window, cx);
        }
    }

    fn enter(&mut self, _: &Enter, _: &mut Window, cx: &mut Context<Self>) {
        cx.emit(InputEvent::Submit(self.text.clone()));
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle);
        self.move_to(self.index_for_position(event.position), cx);
    }

    fn index_for_position(&self, position: Point<Pixels>) -> usize {
        if self.text.is_empty() {
            return 0;
        }
        match (&self.last_layout, self.last_bounds) {
            (Some(line), Some(bounds)) => line.closest_index_for_x(position.x - bounds.left()),
            _ => self.text.len(),
        }
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.text
            .grapheme_indices(true)
            .rev()
            .find_map(|(index, _)| (index < offset).then_some(index))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.text
            .grapheme_indices(true)
            .find_map(|(index, _)| (index > offset).then_some(index))
            .unwrap_or(self.text.len())
    }

    fn replace(&mut self, range: &Range<usize>, new_text: &str, cx: &mut Context<Self>) {
        self.text = format!(
            "{}{new_text}{}",
            &self.text[..range.start],
            &self.text[range.end..]
        )
        .into();
        cx.emit(InputEvent::Change(self.text.clone()));
        cx.notify();
    }

    fn target_range(&self, range_utf16: Option<&Range<usize>>) -> Range<usize> {
        range_utf16
            .map(|range| self.range_from_utf16(range))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone())
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf16_count = 0;
        self.text
            .char_indices()
            .find(|(_, ch)| {
                let reached = utf16_count >= offset;
                utf16_count += ch.len_utf16();
                reached
            })
            .map_or(self.text.len(), |(index, _)| index)
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        self.text[..offset].chars().map(char::len_utf16).sum()
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range.start)..self.offset_from_utf16(range.end)
    }
}

impl EntityInputHandler for InputState {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.text[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.marked_range = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.target_range(range_utf16.as_ref());
        let cursor = range.start + new_text.len();
        self.marked_range = None;
        self.selected_range = cursor..cursor;
        self.replace(&range, new_text, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.target_range(range_utf16.as_ref());
        let marked = range.start..range.start + new_text.len();
        self.marked_range = (!new_text.is_empty()).then_some(marked.clone());
        self.replace(&range, new_text, cx);
        self.selected_range = new_selected_range_utf16
            .map(|selected| self.range_from_utf16(&selected))
            .map_or(marked.end..marked.end, |selected| {
                marked.start + selected.start..marked.start + selected.end
            });
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let line = self.last_layout.as_ref()?;
        let range = self.range_from_utf16(&range_utf16);
        Some(Bounds::from_corners(
            point(bounds.left() + line.x_for_index(range.start), bounds.top()),
            point(bounds.left() + line.x_for_index(range.end), bounds.bottom()),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let local = self.last_bounds?.localize(&point)?;
        let index = self.last_layout.as_ref()?.index_for_x(local.x)?;
        Some(self.offset_to_utf16(index))
    }
}

/// A text field bound to an [`InputState`] entity set with [`Input::state`].
#[derive(IntoElement, Default)]
pub struct Input {
    state: Option<Entity<InputState>>,
    placeholder: SharedString,
    disabled: bool,
    style: StyleRefinement,
}

impl_styled!(Input);

impl Input {
    /// Creates an input; [`Input::state`] must be set before rendering.
    pub fn new() -> Self {
        Self::default()
    }

    /// Binds the input to its state entity.
    pub fn state(mut self, state: &Entity<InputState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// Sets the text shown while the input is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Disables focusing and editing.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.expect("Input requires .state(&entity)");
        let theme = cx.theme();
        let focused = state.read(cx).focus_handle.is_focused(window);
        let field = div()
            .flex()
            .items_center()
            .h(px(36.))
            .w_full()
            .px_3()
            .rounded(theme.radius_md)
            .border_1()
            .border_color(if focused { theme.ring } else { theme.input })
            .bg(theme.background)
            .text_color(theme.foreground)
            .text_size(theme.text_sm);
        let mut root = if self.disabled {
            field.opacity(0.5).cursor_not_allowed()
        } else {
            editable(field, &state, cx)
        };
        root.style().refine(&self.style);
        root.child(TextElement {
            state,
            placeholder: self.placeholder,
        })
    }
}

fn editable(field: Div, state: &Entity<InputState>, cx: &App) -> Div {
    field
        .key_context(KEY_CONTEXT)
        .track_focus(&state.read(cx).focus_handle)
        .cursor(CursorStyle::IBeam)
        .on_action(listener(state, InputState::backspace))
        .on_action(listener(state, InputState::delete))
        .on_action(listener(state, InputState::left))
        .on_action(listener(state, InputState::right))
        .on_action(listener(state, InputState::home))
        .on_action(listener(state, InputState::end))
        .on_action(listener(state, InputState::select_all))
        .on_action(listener(state, InputState::paste))
        .on_action(listener(state, InputState::enter))
        .on_mouse_down(
            MouseButton::Left,
            listener(state, InputState::on_mouse_down),
        )
}

/// Adapts an `InputState` method into an element event listener.
fn listener<E: ?Sized + 'static>(
    state: &Entity<InputState>,
    method: fn(&mut InputState, &E, &mut Window, &mut Context<InputState>),
) -> impl Fn(&E, &mut Window, &mut App) + 'static {
    let state = state.clone();
    move |event, window, cx| state.update(cx, |state, cx| method(state, event, window, cx))
}

/// Paints the text, caret and selection and registers the platform input handler.
struct TextElement {
    state: Entity<InputState>,
    placeholder: SharedString,
}

struct TextPrepaint {
    line: ShapedLine,
    cursor: Option<PaintQuad>,
    selection: Option<PaintQuad>,
}

impl IntoElement for TextElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = TextPrepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> TextPrepaint {
        let line = self.shape_line(window, cx);
        let state = self.state.read(cx);
        let range = state.selected_range.clone();
        let x = |offset| bounds.left() + line.x_for_index(offset);
        let (cursor, selection) = if range.is_empty() {
            let caret = Bounds::new(
                point(x(range.end), bounds.top()),
                size(px(1.), bounds.size.height),
            );
            (Some(fill(caret, cx.theme().foreground)), None)
        } else {
            let selected = Bounds::from_corners(
                point(x(range.start), bounds.top()),
                point(x(range.end), bounds.bottom()),
            );
            (None, Some(fill(selected, cx.theme().ring.opacity(0.25))))
        };
        TextPrepaint {
            line,
            cursor,
            selection,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        prepaint: &mut TextPrepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.state.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.state.clone()),
            cx,
        );
        if let Some(selection) = prepaint.selection.take() {
            window.paint_quad(selection);
        }
        let line = std::mem::take(&mut prepaint.line);
        line.paint(bounds.origin, window.line_height(), window, cx)
            .ok();
        if focus_handle.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            window.paint_quad(cursor);
        }
        self.state.update(cx, |state, _| {
            state.last_layout = Some(line);
            state.last_bounds = Some(bounds);
        });
    }
}

impl TextElement {
    fn shape_line(&self, window: &mut Window, cx: &App) -> ShapedLine {
        let text = self.state.read(cx).text.clone();
        let style = window.text_style();
        let (content, color) = if text.is_empty() {
            (self.placeholder.clone(), cx.theme().muted_foreground)
        } else {
            (text, style.color)
        };
        let run = TextRun {
            len: content.len(),
            font: style.font(),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let font_size = style.font_size.to_pixels(window.rem_size());
        window
            .text_system()
            .shape_line(content, font_size, &[run], None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;

    #[gpui::test]
    fn set_text_and_clear(cx: &mut TestAppContext) {
        let window = cx.add_empty_window();
        let state = window.update(|window, cx| cx.new(|cx| InputState::new(window, cx)));
        state.update(window, |state, cx| state.set_text("héllo", cx));
        state.read_with(window, |state, _| {
            assert_eq!(state.text(), "héllo");
            assert_eq!(state.cursor(), "héllo".len());
            assert_eq!(state.previous_boundary(3), 1);
            assert_eq!(state.offset_to_utf16(3), 2);
            assert_eq!(state.offset_from_utf16(2), 3);
        });
        state.update(window, |state, cx| state.clear(cx));
        assert_eq!(state.read_with(window, |state, _| state.text()), "");
    }

    #[test]
    fn setters_store_values() {
        let input = Input::new().placeholder("Email").disabled(true);
        assert_eq!(input.placeholder, "Email");
        assert!(input.disabled);
        assert!(input.state.is_none());
    }
}
