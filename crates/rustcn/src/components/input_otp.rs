//! shadcn `<InputOTP>`: a one-time code typed into a row of slots.

mod code;

use std::{ops::Range, panic::Location};

use gpui::{
    AnyElement, App, Bounds, BoxShadow, Context, CursorStyle, Div, ElementId, ElementInputHandler,
    Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable, Hsla, KeyBinding,
    MouseButton, Pixels, SharedString, Stateful, StyleRefinement, UTF16Selection, Window, canvas,
    div, point, prelude::*, px, transparent_black,
};

use crate::{
    components::{
        input::{Backspace, FocusNext, FocusPrevious, Paste, buffer::utf16_to_utf8},
        native_select::invalid_ring,
    },
    icon::{Icon, IconName},
    theme::{ActiveTheme, Theme, ThemeMode},
};

const KEY_CONTEXT: &str = "InputOtp";

/// Binds the editing keys of a focused input OTP.
pub(crate) fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, context),
        KeyBinding::new("secondary-v", Paste, context),
        KeyBinding::new("tab", FocusNext, context),
        KeyBinding::new("shift-tab", FocusPrevious, context),
    ]);
}

/// Which characters the code accepts (input-otp `REGEXP_ONLY_DIGITS`,
/// `REGEXP_ONLY_DIGITS_AND_CHARS`).
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputOtpPattern {
    /// Every character that is not a control character.
    #[default]
    Any,
    /// The ASCII digits 0 to 9.
    Digits,
    /// The ASCII digits and the ASCII letters.
    DigitsAndChars,
}

impl InputOtpPattern {
    /// Whether the code accepts `ch`.
    fn accepts(self, ch: char) -> bool {
        match self {
            Self::Any => !ch.is_control(),
            Self::Digits => ch.is_ascii_digit(),
            Self::DigitsAndChars => ch.is_ascii_alphanumeric(),
        }
    }
}

/// Emitted by [`InputOtpState`] when the user changes the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputOtpEvent {
    Change,
}

/// The value and the focus of an [`InputOtp`]. Create it in a view with
/// `cx.new(InputOtpState::new)` to read or set the value, and subscribe to [`InputOtpEvent`].
pub struct InputOtpState {
    focus_handle: FocusHandle,
    value: String,
    max_length: usize,
    pattern: InputOtpPattern,
    disabled: bool,
}

/// A child of [`InputOtp`]: a group of slots or a separator.
pub enum InputOtpChild {
    Group(InputOtpGroup),
    Separator(InputOtpSeparator),
}

impl From<InputOtpGroup> for InputOtpChild {
    fn from(group: InputOtpGroup) -> Self {
        Self::Group(group)
    }
}

impl From<InputOtpSeparator> for InputOtpChild {
    fn from(separator: InputOtpSeparator) -> Self {
        Self::Separator(separator)
    }
}

/// A one-time code input: a row of groups of slots, one character per slot. Without
/// [`InputOtp::state`] it keeps its own value, keyed by its id, which defaults to the call site
/// of [`InputOtp::new`].
#[derive(IntoElement)]
pub struct InputOtp {
    id: ElementId,
    state: Option<Entity<InputOtpState>>,
    max_length: usize,
    pattern: InputOtpPattern,
    disabled: bool,
    style: StyleRefinement,
    children: Vec<InputOtpChild>,
}

/// A row of [`InputOtpSlot`]s that share their borders, with rounded outer corners.
#[derive(Default)]
pub struct InputOtpGroup {
    style: StyleRefinement,
    slots: Vec<InputOtpSlot>,
}

/// A box that shows one character of the value of its [`InputOtp`].
#[derive(Default)]
pub struct InputOtpSlot {
    index: usize,
    invalid: bool,
    style: StyleRefinement,
}

/// A minus sign between two [`InputOtpGroup`]s.
#[derive(Default)]
pub struct InputOtpSeparator {
    style: StyleRefinement,
}

impl_styled!(InputOtp, InputOtpGroup, InputOtpSlot, InputOtpSeparator);

impl Default for InputOtp {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl InputOtp {
    /// An enabled input of 6 characters that accepts any character, identified by its call
    /// site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            state: None,
            max_length: 6,
            pattern: InputOtpPattern::default(),
            disabled: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id, which also keys the value of an input without state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// The state that holds the value, owned by your view.
    pub fn state(mut self, state: &Entity<InputOtpState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// The number of characters of the code.
    pub fn max_length(mut self, max_length: usize) -> Self {
        self.max_length = max_length;
        self
    }

    /// The characters the code accepts.
    pub fn pattern(mut self, pattern: InputOtpPattern) -> Self {
        self.pattern = pattern;
        self
    }

    /// Disables the input: half opacity, and it takes no focus, click or key.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Adds a group of slots or a separator.
    pub fn child(mut self, child: impl Into<InputOtpChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds groups of slots or separators.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<InputOtpChild>>,
    ) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl RenderOnce for InputOtp {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = self.resolve_state(window, cx);
        let slots = self.slots(&state, window, cx);
        let mut root = self.base(&theme);
        root.style().refine(&self.style);
        let root = root.children(
            self.children
                .into_iter()
                .map(|child| child.render(&slots, &theme)),
        );
        if self.disabled {
            root
        } else {
            interactive(root, &state, cx)
        }
    }
}

impl InputOtp {
    /// The state passed with [`InputOtp::state`], or else the one kept for this id. Copies
    /// `max_length`, `pattern` and `disabled`, which the actions and the input handler read.
    fn resolve_state(&self, window: &mut Window, cx: &mut App) -> Entity<InputOtpState> {
        let state = self.state.clone().unwrap_or_else(|| {
            window.use_keyed_state(self.id.clone(), cx, |_, cx| InputOtpState::new(cx))
        });
        let (max_length, pattern, disabled) = (self.max_length, self.pattern, self.disabled);
        state.update(cx, |state, _| {
            state.max_length = max_length;
            state.pattern = pattern;
            state.disabled = disabled;
        });
        state
    }

    /// What the slots show: the value, and the active slot while the input is focused.
    fn slots(&self, state: &Entity<InputOtpState>, window: &Window, cx: &App) -> Slots {
        let state = state.read(cx);
        let value: Vec<char> = state.value.chars().collect();
        let focused = !self.disabled && state.focus_handle.is_focused(window);
        let active = focused
            .then(|| code::active_slot(value.len(), self.max_length))
            .flatten();
        Slots {
            value,
            active,
            max_length: self.max_length,
        }
    }

    fn base(&self, theme: &Theme) -> Stateful<Div> {
        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .items_center()
            .gap_2()
            .text_color(theme.foreground)
            .when(self.disabled, |root| root.opacity(0.5).cursor_not_allowed())
    }
}

/// Focus, mouse, keyboard and text input of an enabled input OTP.
fn interactive(root: Stateful<Div>, state: &Entity<InputOtpState>, cx: &App) -> Stateful<Div> {
    let handle = state.read(cx).focus_handle.clone();
    let root = root
        .key_context(KEY_CONTEXT)
        .track_focus(&handle)
        .cursor(CursorStyle::IBeam)
        .on_action(|_: &FocusNext, window, _| window.focus_next())
        .on_action(|_: &FocusPrevious, window, _| window.focus_prev());
    let root = editing_actions(mouse_handlers(root, handle.clone()), state);
    root.child(input_handler(state.clone(), handle))
}

/// A mouse down focuses the input without moving the caret, and a mouse down elsewhere blurs
/// it.
fn mouse_handlers(root: Stateful<Div>, handle: FocusHandle) -> Stateful<Div> {
    let focus = handle.clone();
    root.on_mouse_down(MouseButton::Left, move |_, window, _| window.focus(&focus))
        .on_mouse_down_out(move |_, window, _| {
            if handle.is_focused(window) {
                window.blur();
            }
        })
}

fn editing_actions(root: Stateful<Div>, state: &Entity<InputOtpState>) -> Stateful<Div> {
    let (backspace, paste) = (state.clone(), state.clone());
    root.on_action(move |_: &Backspace, _, cx| backspace.update(cx, InputOtpState::backspace))
        .on_action(move |_: &Paste, _, cx| paste.update(cx, InputOtpState::paste))
}

/// An empty element over the whole input that receives the typed text while it is focused.
fn input_handler(state: Entity<InputOtpState>, handle: FocusHandle) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| {
            window.handle_input(&handle, ElementInputHandler::new(bounds, state), cx)
        },
    )
    .absolute()
    .size_full()
}

impl InputOtpChild {
    fn render(self, slots: &Slots, theme: &Theme) -> AnyElement {
        match self {
            Self::Group(group) => group.render(slots, theme),
            Self::Separator(separator) => separator.render(),
        }
    }
}

impl InputOtpGroup {
    /// Creates an empty group.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a slot.
    pub fn child(mut self, slot: InputOtpSlot) -> Self {
        self.slots.push(slot);
        self
    }

    /// Adds slots.
    pub fn children(mut self, slots: impl IntoIterator<Item = InputOtpSlot>) -> Self {
        self.slots.extend(slots);
        self
    }

    /// The slots in a row, and a destructive ring around the group when a slot is invalid.
    fn render(self, slots: &Slots, theme: &Theme) -> AnyElement {
        let invalid = self.slots.iter().any(|slot| slot.invalid);
        let count = self.slots.len();
        let mut group = div()
            .relative()
            .flex()
            .items_center()
            .rounded(theme.radius_lg);
        group.style().refine(&self.style);
        group
            .children(self.slots.into_iter().enumerate().map(|(ix, slot)| {
                let place = Place {
                    first: ix == 0,
                    last: ix + 1 == count,
                };
                slot.render(place, slots, theme)
            }))
            .when(invalid, |group| {
                group.child(invalid_ring(group_ring(theme), theme.radius_lg))
            })
            .into_any_element()
    }
}

impl InputOtpSlot {
    /// Creates a valid slot that shows the first character.
    pub fn new() -> Self {
        Self::default()
    }

    /// The index of the character of the value that the slot shows.
    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    /// Shows the slot as invalid, like shadcn `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    fn render(self, place: Place, slots: &Slots, theme: &Theme) -> AnyElement {
        let active = slots.active == Some(self.index);
        let colors = slot_colors(active, self.invalid, theme);
        let mut slot = placed(slot_box(&colors, theme), place, theme);
        slot.style().refine(&self.style);
        let caret = code::shows_caret(self.index, slots.value.len(), slots.active);
        slot.when_some(slots.char_at(self.index), |slot, ch| {
            slot.child(SharedString::from(ch.to_string()))
        })
        .when(caret, |slot| slot.child(caret_line(theme)))
        .into_any_element()
    }
}

impl InputOtpSeparator {
    /// Creates a separator.
    pub fn new() -> Self {
        Self::default()
    }

    fn render(self) -> AnyElement {
        let mut separator = div().flex().items_center();
        separator.style().refine(&self.style);
        separator
            .child(Icon::new(IconName::Minus))
            .into_any_element()
    }
}

impl InputOtpState {
    /// An empty state with its own focus handle, which is a tab stop.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle().tab_stop(true),
            value: String::new(),
            max_length: 6,
            pattern: InputOtpPattern::default(),
            disabled: false,
        }
    }

    /// The current value.
    pub fn value(&self) -> SharedString {
        SharedString::from(self.value.clone())
    }

    /// Replaces the value as given. Does not emit [`InputOtpEvent::Change`].
    pub fn set_value(&mut self, value: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.value = value.into().to_string();
        cx.notify();
    }

    /// Stores `next` and emits [`InputOtpEvent::Change`] when the edit changed the value.
    fn apply(&mut self, next: Option<String>, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if let Some(next) = next {
            self.value = next;
            cx.emit(InputOtpEvent::Change);
        }
        cx.notify();
    }

    fn insert(&mut self, text: &str, cx: &mut Context<Self>) {
        let next = code::insert(&self.value, text, self.max_length, self.pattern);
        self.apply(next, cx);
    }

    fn backspace(&mut self, cx: &mut Context<Self>) {
        self.apply(code::backspace(&self.value), cx);
    }

    fn paste(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.insert(text.trim(), cx);
        }
    }

    /// The UTF-16 length of the value up to the byte offset `end`.
    fn utf16_len(&self, end: usize) -> usize {
        self.value[..end].chars().map(char::len_utf16).sum()
    }
}

impl EventEmitter<InputOtpEvent> for InputOtpState {}

impl Focusable for InputOtpState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for InputOtpState {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let start = utf16_to_utf8(&self.value, range_utf16.start);
        let end = utf16_to_utf8(&self.value, range_utf16.end).max(start);
        actual_range.replace(self.utf16_len(start)..self.utf16_len(end));
        Some(self.value[start..end].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let end = self.utf16_len(self.value.len());
        Some(UTF16Selection {
            range: end..end,
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        None
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {}

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.insert(text, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        _: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(bounds)
    }

    fn character_index_for_point(
        &mut self,
        _: gpui::Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

/// What every slot needs to know about its [`InputOtp`].
struct Slots {
    value: Vec<char>,
    active: Option<usize>,
    max_length: usize,
}

impl Slots {
    /// The character that the slot `index` shows, if any.
    fn char_at(&self, index: usize) -> Option<char> {
        (index < self.max_length)
            .then(|| self.value.get(index).copied())
            .flatten()
    }
}

/// Where a slot sits in its group.
#[derive(Clone, Copy)]
struct Place {
    first: bool,
    last: bool,
}

/// Colors of a slot.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SlotColors {
    background: Hsla,
    border: Hsla,
    ring: Option<Hsla>,
}

/// The slot colors: the background follows the mode; the border follows `invalid`, which
/// wins over `active`; only the active slot has a ring.
fn slot_colors(active: bool, invalid: bool, theme: &Theme) -> SlotColors {
    let dark = theme.mode() == ThemeMode::Dark;
    let background = if dark {
        theme.input.opacity(0.3)
    } else {
        transparent_black()
    };
    let border = match (invalid, active) {
        (true, _) => theme.destructive,
        (false, true) => theme.ring,
        (false, false) => theme.input,
    };
    let ring = match (active, invalid) {
        (false, _) => None,
        (true, true) => Some(group_ring(theme)),
        (true, false) => Some(theme.ring.opacity(0.5)),
    };
    SlotColors {
        background,
        border,
        ring,
    }
}

/// The destructive ring of an invalid group, or of an active invalid slot.
fn group_ring(theme: &Theme) -> Hsla {
    match theme.mode() {
        ThemeMode::Light => theme.destructive.opacity(0.2),
        ThemeMode::Dark => theme.destructive.opacity(0.4),
    }
}

/// A 32px square with top, bottom and right borders, and its ring when active.
fn slot_box(colors: &SlotColors, theme: &Theme) -> Div {
    div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(32.))
        .border_t_1()
        .border_b_1()
        .border_r_1()
        .border_color(colors.border)
        .bg(colors.background)
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .when_some(colors.ring, |slot, ring| slot.shadow(ring_shadow(ring)))
}

/// The left border and rounded left corners of the first slot of a group, and the rounded
/// right corners of the last one.
fn placed(slot: Div, place: Place, theme: &Theme) -> Div {
    slot.when(place.first, |slot| {
        slot.border_l_1().rounded_l(theme.radius_lg)
    })
    .when(place.last, |slot| slot.rounded_r(theme.radius_lg))
}

/// `ring-3` in `color`.
fn ring_shadow(color: Hsla) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(3.),
    }]
}

/// The steady 1 x 16px caret centered in the active empty slot.
fn caret_line(theme: &Theme) -> Div {
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .child(div().w(px(1.)).h(px(16.)).bg(theme.foreground))
}

#[cfg(test)]
mod tests {
    use gpui::Styled;

    use super::*;

    #[test]
    fn setters_store_values() {
        let otp = InputOtp::new()
            .id("otp")
            .max_length(4)
            .pattern(InputOtpPattern::Digits)
            .disabled(true)
            .child(InputOtpGroup::new())
            .children([InputOtpSeparator::new(), InputOtpSeparator::new()])
            .gap_4();
        assert_eq!(otp.id, ElementId::Name("otp".into()));
        assert_eq!(otp.max_length, 4);
        assert_eq!(otp.pattern, InputOtpPattern::Digits);
        assert!(otp.disabled);
        assert_eq!(otp.children.len(), 3);
        assert!(otp.style.gap.width.is_some());

        let group = InputOtpGroup::new()
            .child(InputOtpSlot::new())
            .children([InputOtpSlot::new(), InputOtpSlot::new()]);
        assert_eq!(group.slots.len(), 3);

        let slot = InputOtpSlot::new().index(3).invalid(true).w(px(44.));
        assert_eq!(slot.index, 3);
        assert!(slot.invalid);
        assert!(slot.style.size.width.is_some());

        let separator = InputOtpSeparator::new().mx_2();
        assert!(separator.style.margin.left.is_some());
    }

    #[test]
    fn defaults() {
        let otp = InputOtp::new();
        assert!(otp.state.is_none());
        assert_eq!(otp.max_length, 6);
        assert_eq!(otp.pattern, InputOtpPattern::Any);
        assert!(!otp.disabled);
        assert!(otp.children.is_empty());
        let slot = InputOtpSlot::new();
        assert_eq!(slot.index, 0);
        assert!(!slot.invalid);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let (first, second) = (InputOtp::new(), InputOtp::new());
        assert!(matches!(first.id, ElementId::CodeLocation(_)));
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn patterns_accept_their_characters() {
        let cases = [
            ('7', true, true, true),
            ('a', true, false, true),
            ('Z', true, false, true),
            ('-', true, false, false),
            (' ', true, false, false),
            ('é', true, false, false),
            ('\n', false, false, false),
        ];
        for (ch, any, digits, digits_and_chars) in cases {
            assert_eq!(InputOtpPattern::Any.accepts(ch), any, "Any {ch:?}");
            assert_eq!(InputOtpPattern::Digits.accepts(ch), digits, "Digits {ch:?}");
            assert_eq!(
                InputOtpPattern::DigitsAndChars.accepts(ch),
                digits_and_chars,
                "DigitsAndChars {ch:?}"
            );
        }
    }

    #[test]
    fn slot_colors_follow_active_invalid_and_mode() {
        for theme in [Theme::light(), Theme::dark()] {
            let dark = theme.mode() == ThemeMode::Dark;
            let (background, destructive_ring) = if dark {
                (theme.input.opacity(0.3), theme.destructive.opacity(0.4))
            } else {
                (transparent_black(), theme.destructive.opacity(0.2))
            };
            let cases = [
                (false, false, theme.input, None),
                (true, false, theme.ring, Some(theme.ring.opacity(0.5))),
                (false, true, theme.destructive, None),
                (true, true, theme.destructive, Some(destructive_ring)),
            ];
            for (active, invalid, border, ring) in cases {
                assert_eq!(
                    slot_colors(active, invalid, &theme),
                    SlotColors {
                        background,
                        border,
                        ring
                    },
                    "active {active}, invalid {invalid}, dark {dark}"
                );
            }
        }
    }

    #[test]
    fn group_ring_follows_mode() {
        let (light, dark) = (Theme::light(), Theme::dark());
        assert_eq!(group_ring(&light), light.destructive.opacity(0.2));
        assert_eq!(group_ring(&dark), dark.destructive.opacity(0.4));
    }
}
