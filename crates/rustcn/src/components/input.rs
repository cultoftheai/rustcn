//! shadcn `<Input>`: a one-line text field.

use std::{ops::Range, panic::Location, path::PathBuf};

use gpui::{
    Action, App, Bounds, ClipboardItem, Context, CursorStyle, Div, ElementId, Entity,
    EntityInputHandler, EventEmitter, FocusHandle, Focusable, FontWeight, Hsla, KeyBinding,
    MouseButton, MouseDownEvent, MouseMoveEvent, PathPromptOptions, Pixels, ShapedLine,
    SharedString, Stateful, StyleRefinement, UTF16Selection, Window, div, point, prelude::*, px,
    transparent_black,
};

use crate::{
    components::{button::refine_style, button_group::take_joint, native_select::invalid_ring},
    theme::{ActiveTheme, Theme, ThemeMode},
};

pub(crate) mod buffer;
pub(crate) mod line;

use buffer::{Buffer, utf16_to_utf8};
use line::{Line, from_display, to_display};

gpui::actions!(
    input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        Home,
        End,
        SelectToStart,
        SelectToEnd,
        SelectAll,
        Copy,
        Cut,
        Paste,
        FocusNext,
        FocusPrevious
    ]
);

const KEY_CONTEXT: &str = "Input";

/// Binds the editing keys of a focused input.
pub(crate) fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, context),
        KeyBinding::new("delete", Delete, context),
        KeyBinding::new("left", Left, context),
        KeyBinding::new("right", Right, context),
        KeyBinding::new("shift-left", SelectLeft, context),
        KeyBinding::new("shift-right", SelectRight, context),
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

/// What an [`Input`] shows: plain text, one bullet per character (shadcn `type="password"`),
/// or a file picker (shadcn `type="file"`).
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputType {
    #[default]
    Text,
    Password,
    /// A "Choose File" button and the name of the chosen file. A click opens the file dialog
    /// of the system; [`InputState::paths`] holds the choice.
    File,
}

/// Emitted by [`InputState`] when the user changes the text or chooses a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputEvent {
    Change,
}

/// The text, selection, caret and focus of an [`Input`]. Create it in a view with
/// `cx.new(InputState::new)` to read or set the text, and subscribe to [`InputEvent`].
pub struct InputState {
    focus_handle: FocusHandle,
    buffer: Buffer,
    masked: bool,
    disabled: bool,
    scroll: Pixels,
    selecting: bool,
    last_bounds: Option<Bounds<Pixels>>,
    last_line: Option<ShapedLine>,
    paths: Vec<PathBuf>,
}

/// A one-line text field. Without [`Input::state`] it keeps its own text, keyed by its id,
/// which defaults to the call site of [`Input::new`].
#[derive(IntoElement)]
pub struct Input {
    id: ElementId,
    state: Option<Entity<InputState>>,
    placeholder: SharedString,
    input_type: InputType,
    disabled: bool,
    invalid: bool,
    bare: bool,
    style: StyleRefinement,
}

impl_styled!(Input);

impl Default for Input {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Input {
    /// An empty text input, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            state: None,
            placeholder: SharedString::default(),
            input_type: InputType::default(),
            disabled: false,
            invalid: false,
            bare: false,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id, which also keys the text of an input without state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// The state that holds the text, owned by your view.
    pub fn state(mut self, state: &Entity<InputState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// The text shown in the muted color while the input is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Shows the text, or one bullet per character with [`InputType::Password`].
    pub fn input_type(mut self, input_type: InputType) -> Self {
        self.input_type = input_type;
        self
    }

    /// Disables the input: half opacity, and it takes no focus, click or key.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the input as invalid, like shadcn `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Drops the border, background, radius and ring, for an input inside an `InputGroup`.
    pub(crate) fn bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = self.resolve_state(window, cx);
        let focused = state.read(cx).focus_handle.is_focused(window);
        let colors = colors(focused, self.invalid, self.disabled, &theme);
        let mut root = self
            .base(colors, &theme)
            .when(self.bare, strip)
            .when_some(take_joint(cx), |root, joint| joint.apply(root));
        refine_style(&mut root, &self.style);
        let file = self.input_type == InputType::File;
        let root = root
            .when(file, |root| root.child(file_picker(state.read(cx).paths())))
            .when(!file, |root| {
                root.child(Line::new(state.clone(), self.placeholder))
            })
            .when_some(colors.ring.filter(|_| !self.bare), |root, ring| {
                root.child(invalid_ring(ring, theme.radius_lg))
            });
        match (self.disabled, file) {
            (true, _) => root,
            (false, true) => picks_a_file(root, &state),
            (false, false) => interactive(root, &state, cx),
        }
    }
}

impl Input {
    /// The state passed with [`Input::state`], or else the one kept for this id. Copies the
    /// type and `disabled`, which the actions and the input handler of the state read.
    fn resolve_state(&self, window: &mut Window, cx: &mut App) -> Entity<InputState> {
        let state = self.state.clone().unwrap_or_else(|| {
            window.use_keyed_state(self.id.clone(), cx, |_, cx| InputState::new(cx))
        });
        let (masked, disabled) = (self.input_type == InputType::Password, self.disabled);
        state.update(cx, |state, _| {
            state.masked = masked;
            state.disabled = disabled;
        });
        state
    }

    fn base(&self, colors: InputColors, theme: &Theme) -> Stateful<Div> {
        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .items_center()
            .w_full()
            .min_w_0()
            .h(px(32.))
            .px_2p5()
            .py_1()
            .border_1()
            .border_color(colors.border)
            .bg(colors.background)
            .rounded(theme.radius_lg)
            .text_size(theme.text_sm)
            .line_height(px(20.))
            .text_left()
            .text_color(theme.foreground)
            .when(self.disabled, |root| root.opacity(0.5).cursor_default())
    }
}

/// The box of a bare input or textarea: no border, a transparent background and square
/// corners.
pub(crate) fn strip(root: Stateful<Div>) -> Stateful<Div> {
    root.border_0().bg(transparent_black()).rounded(px(0.))
}

/// The "Choose File" button, in medium text on a 24px line, 4px before the name of the chosen
/// file.
fn file_picker(paths: &[PathBuf]) -> Div {
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(
            div()
                .flex()
                .items_center()
                .h(px(24.))
                .font_weight(FontWeight::MEDIUM)
                .child("Choose File"),
        )
        .child(file_label(paths))
}

/// The name of the chosen file, or "No file chosen".
fn file_label(paths: &[PathBuf]) -> SharedString {
    paths
        .first()
        .and_then(|path| path.file_name())
        .map(|name| SharedString::from(name.to_string_lossy().into_owned()))
        .unwrap_or_else(|| SharedString::from("No file chosen"))
}

/// A click opens the file dialog of the system and keeps the chosen file in the state.
fn picks_a_file(root: Stateful<Div>, state: &Entity<InputState>) -> Stateful<Div> {
    let state = state.clone();
    root.cursor_pointer().on_click(move |_, window, cx| {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        let state = state.clone();
        window
            .spawn(cx, async move |cx| {
                if let Ok(Ok(Some(paths))) = chosen.await {
                    state.update(cx, |state, cx| state.choose(paths, cx)).ok();
                }
            })
            .detach();
    })
}

/// Focus, mouse and keyboard handling of an enabled input.
fn interactive(root: Stateful<Div>, state: &Entity<InputState>, cx: &App) -> Stateful<Div> {
    let handle = state.read(cx).focus_handle.clone();
    let root = root
        .key_context(KEY_CONTEXT)
        .track_focus(&handle)
        .cursor(CursorStyle::IBeam)
        .on_action(|_: &FocusNext, window, _| window.focus_next())
        .on_action(|_: &FocusPrevious, window, _| window.focus_prev());
    editing_actions(mouse_handlers(root, state, handle), state)
}

/// A mouse down focuses the input and places the caret, a drag selects, and a mouse down
/// elsewhere blurs it.
fn mouse_handlers(
    root: Stateful<Div>,
    state: &Entity<InputState>,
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

fn editing_actions(root: Stateful<Div>, state: &Entity<InputState>) -> Stateful<Div> {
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
    let root = on::<Home>(root, state, |state, cx| state.navigate(cx, Buffer::home));
    let root = on::<End>(root, state, |state, cx| state.navigate(cx, Buffer::end));
    let root = on::<SelectToStart>(root, state, |state, cx| {
        state.navigate(cx, Buffer::select_to_start)
    });
    let root = on::<SelectToEnd>(root, state, |state, cx| {
        state.navigate(cx, Buffer::select_to_end)
    });
    let root = on::<SelectAll>(root, state, |state, cx| {
        state.navigate(cx, Buffer::select_all)
    });
    let root = on::<Copy>(root, state, InputState::copy);
    let root = on::<Cut>(root, state, InputState::cut);
    on::<Paste>(root, state, InputState::paste)
}

type StateAction = fn(&mut InputState, &mut Context<InputState>);

/// Runs `handler` on the state when the action `A` reaches the input.
fn on<A: Action>(
    root: Stateful<Div>,
    state: &Entity<InputState>,
    handler: StateAction,
) -> Stateful<Div> {
    let state = state.clone();
    root.on_action(move |_: &A, _, cx| state.update(cx, handler))
}

impl InputState {
    /// An empty state with its own focus handle, which is a tab stop.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle().tab_stop(true),
            buffer: Buffer::default(),
            masked: false,
            disabled: false,
            scroll: px(0.),
            selecting: false,
            last_bounds: None,
            last_line: None,
            paths: Vec::new(),
        }
    }

    /// The current text.
    pub fn text(&self) -> SharedString {
        SharedString::from(self.buffer.text().to_owned())
    }

    /// Replaces the text and puts the caret at its end. Does not emit [`InputEvent::Change`].
    pub fn set_text(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.buffer.set_text(&text.into());
        cx.notify();
    }

    /// The file chosen in an input of [`InputType::File`], or none.
    pub fn paths(&self) -> &[PathBuf] {
        &self.paths
    }

    /// Keeps the files chosen in the file dialog and emits [`InputEvent::Change`].
    fn choose(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.paths = paths;
        cx.emit(InputEvent::Change);
        cx.notify();
    }

    /// Applies an edit and emits [`InputEvent::Change`] when the text changed.
    fn edit(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Buffer) -> bool) {
        if edit(&mut self.buffer) {
            cx.emit(InputEvent::Change);
        }
        cx.notify();
    }

    /// Moves the caret or the selection.
    fn navigate(&mut self, cx: &mut Context<Self>, step: impl FnOnce(&mut Buffer)) {
        step(&mut self.buffer);
        cx.notify();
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
            self.edit(cx, |buffer| buffer.replace(None, &text.replace('\n', " ")));
        }
    }

    /// The selected text, unless it is empty or masked: a password is never copied.
    fn copyable_selection(&self) -> Option<String> {
        let text = self.buffer.selected_text();
        (!self.masked && !text.is_empty()).then(|| text.to_owned())
    }

    /// A click places the caret, a double click selects the word under the pointer (the whole
    /// text when masked), and a triple click selects the whole text.
    fn mouse_down(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        let offset = self.offset_for_x(event.position.x);
        self.selecting = event.click_count < 2;
        match event.click_count {
            0 | 1 => self.place_caret(offset, event.modifiers.shift, cx),
            2 if !self.masked => self.navigate(cx, |buffer| buffer.select_word(offset)),
            _ => self.navigate(cx, Buffer::select_all),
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
            let offset = self.offset_for_x(event.position.x);
            self.navigate(cx, |buffer| buffer.select_to(offset));
        }
    }

    /// The text offset of the character boundary nearest to the window x `x`.
    fn offset_for_x(&self, x: Pixels) -> usize {
        let (Some(bounds), Some(line)) = (self.last_bounds, self.last_line.as_ref()) else {
            return 0;
        };
        if self.buffer.text().is_empty() {
            return 0;
        }
        let display = line.closest_index_for_x(x - bounds.left() + self.scroll);
        from_display(self.buffer.text(), display, self.masked)
    }

    /// The window x of the text offset `offset`, after the last paint.
    fn x_for_offset(&self, offset: usize, bounds: Bounds<Pixels>) -> Option<Pixels> {
        let line = self.last_line.as_ref()?;
        let display = to_display(self.buffer.text(), offset, self.masked);
        Some(bounds.left() - self.scroll + line.x_for_index(display))
    }
}

impl EventEmitter<InputEvent> for InputState {}

impl Focusable for InputState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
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
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.buffer.range_from_utf16(&range_utf16);
        Some(Bounds::from_corners(
            point(self.x_for_offset(range.start, bounds)?, bounds.top()),
            point(self.x_for_offset(range.end, bounds)?, bounds.bottom()),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let bounds = self.last_bounds?;
        let line = self.last_line.as_ref()?;
        let display = line.index_for_x(point.x - bounds.left() + self.scroll)?;
        let offset = from_display(self.buffer.text(), display, self.masked);
        Some(self.buffer.offset_to_utf16(offset))
    }
}

/// Colors of the box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct InputColors {
    pub(crate) background: Hsla,
    pub(crate) border: Hsla,
    pub(crate) ring: Option<Hsla>,
}

/// The box colors: the background follows `disabled` and the mode; the border and the ring
/// follow `invalid`, which wins over `focused`, which counts only when enabled.
pub(crate) fn colors(focused: bool, invalid: bool, disabled: bool, theme: &Theme) -> InputColors {
    let dark = theme.mode() == ThemeMode::Dark;
    let background = match (disabled, dark) {
        (false, false) => transparent_black(),
        (false, true) => theme.input.opacity(0.3),
        (true, false) => theme.input.opacity(0.5),
        (true, true) => theme.input.opacity(0.8),
    };
    let (border, ring) = match (invalid, focused && !disabled, dark) {
        (true, _, false) => (theme.destructive, Some(theme.destructive.opacity(0.2))),
        (true, _, true) => (
            theme.destructive.opacity(0.5),
            Some(theme.destructive.opacity(0.4)),
        ),
        (false, true, _) => (theme.ring, Some(theme.ring.opacity(0.5))),
        (false, false, _) => (theme.input, None),
    };
    InputColors {
        background,
        border,
        ring,
    }
}

#[cfg(test)]
mod tests {
    use gpui::Styled;

    use super::*;

    #[test]
    fn setters_store_values() {
        let input = Input::new()
            .id("name")
            .placeholder("Name")
            .input_type(InputType::Password)
            .disabled(true)
            .invalid(true)
            .max_w(px(320.));
        assert_eq!(input.id, ElementId::Name("name".into()));
        assert_eq!(input.placeholder, SharedString::from("Name"));
        assert_eq!(input.input_type, InputType::Password);
        assert!(input.disabled);
        assert!(input.invalid);
        assert!(input.style.max_size.width.is_some());
    }

    #[test]
    fn file_label_names_the_chosen_file() {
        assert_eq!(file_label(&[]), SharedString::from("No file chosen"));
        let chosen = [PathBuf::from("/photos/avatar.png")];
        assert_eq!(file_label(&chosen), SharedString::from("avatar.png"));
    }

    #[test]
    fn defaults() {
        let input = Input::new();
        assert!(input.state.is_none());
        assert_eq!(input.placeholder, SharedString::default());
        assert_eq!(input.input_type, InputType::Text);
        assert!(!input.disabled);
        assert!(!input.invalid);
        assert!(!input.bare);
    }

    #[test]
    fn bare_setter_is_stored() {
        assert!(Input::new().bare(true).bare);
    }

    #[test]
    fn colors_follow_focus_invalid_disabled_and_mode() {
        let (light, dark) = (Theme::light(), Theme::dark());
        let cases = [
            (
                false,
                false,
                false,
                &light,
                transparent_black(),
                light.input,
                None,
            ),
            (
                true,
                false,
                false,
                &light,
                transparent_black(),
                light.ring,
                Some(light.ring.opacity(0.5)),
            ),
            (
                true,
                true,
                false,
                &light,
                transparent_black(),
                light.destructive,
                Some(light.destructive.opacity(0.2)),
            ),
            (
                true,
                false,
                true,
                &light,
                light.input.opacity(0.5),
                light.input,
                None,
            ),
            (
                false,
                false,
                false,
                &dark,
                dark.input.opacity(0.3),
                dark.input,
                None,
            ),
            (
                false,
                true,
                false,
                &dark,
                dark.input.opacity(0.3),
                dark.destructive.opacity(0.5),
                Some(dark.destructive.opacity(0.4)),
            ),
            (
                true,
                false,
                true,
                &dark,
                dark.input.opacity(0.8),
                dark.input,
                None,
            ),
        ];
        for (focused, invalid, disabled, theme, background, border, ring) in cases {
            assert_eq!(
                colors(focused, invalid, disabled, theme),
                InputColors {
                    background,
                    border,
                    ring
                },
                "focused {focused}, invalid {invalid}, disabled {disabled}, {:?}",
                theme.mode()
            );
        }
    }
}
