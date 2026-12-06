//! shadcn `<InputGroup>`: an input or a textarea with addons (icons, text, buttons) inside one
//! bordered box.

mod addon_scope;

use std::panic::Location;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, Edges, ElementId, Entity, FocusHandle,
    Focusable, FontWeight, Hsla, MouseButton, Pixels, SharedString, StyleRefinement, Window, div,
    prelude::*, px,
};

use crate::{
    components::{
        button::{Button, ButtonVariant},
        button_group::take_joint,
        input::{self, Input, InputColors, InputState, InputType},
        native_select::invalid_ring,
        textarea::{Textarea, TextareaState},
    },
    theme::{ActiveTheme, Theme},
};
use addon_scope::AddonBox;
pub(crate) use addon_scope::{AddonChild, report};

/// Where an addon sits: before or after the control in the row, or above or below it.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputGroupAddonAlign {
    #[default]
    InlineStart,
    InlineEnd,
    BlockStart,
    BlockEnd,
}

/// The size of an [`InputGroupButton`]: shadcn `xs`, `sm`, `icon-xs` and `icon-sm`.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputGroupButtonSize {
    #[default]
    ExtraSmall,
    Small,
    IconExtraSmall,
    IconSmall,
}

/// A child of an [`InputGroup`]: its control or an addon.
pub enum InputGroupChild {
    Input(InputGroupInput),
    Textarea(InputGroupTextarea),
    Addon(InputGroupAddon),
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One bordered box that holds an [`InputGroupInput`] or an [`InputGroupTextarea`] and its
/// addons. The control drives the border: focused, invalid or disabled.
#[derive(IntoElement, Default)]
pub struct InputGroup {
    style: StyleRefinement,
    children: Vec<InputGroupChild>,
    in_combobox_content: bool,
}

/// The one-line control of an [`InputGroup`]: an [`Input`] without its own border.
pub struct InputGroupInput {
    id: ElementId,
    state: Option<Entity<InputState>>,
    placeholder: SharedString,
    input_type: InputType,
    disabled: bool,
    invalid: bool,
    style: StyleRefinement,
}

/// The multi-line control of an [`InputGroup`]: a [`Textarea`] without its own border.
pub struct InputGroupTextarea {
    id: ElementId,
    state: Option<Entity<TextareaState>>,
    placeholder: SharedString,
    disabled: bool,
    invalid: bool,
    submit_on_enter: bool,
    style: StyleRefinement,
}

/// Icons, text or buttons next to the control of an [`InputGroup`]. A click on it focuses the
/// control.
#[derive(Default)]
pub struct InputGroupAddon {
    align: InputGroupAddonAlign,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A small ghost [`Button`] for an [`InputGroupAddon`].
#[derive(IntoElement)]
pub struct InputGroupButton {
    id: ElementId,
    variant: ButtonVariant,
    size: InputGroupButtonSize,
    disabled: bool,
    expanded: bool,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// Muted text and icons, 8px apart, inside an [`InputGroupAddon`].
#[derive(IntoElement, Default)]
pub struct InputGroupText {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(
    InputGroup,
    InputGroupInput,
    InputGroupTextarea,
    InputGroupAddon,
    InputGroupButton,
    InputGroupText
);
impl_parent_element!(InputGroupAddon, InputGroupButton, InputGroupText);

impl From<InputGroupInput> for InputGroupChild {
    fn from(input: InputGroupInput) -> Self {
        Self::Input(input)
    }
}

impl From<InputGroupTextarea> for InputGroupChild {
    fn from(textarea: InputGroupTextarea) -> Self {
        Self::Textarea(textarea)
    }
}

impl From<InputGroupAddon> for InputGroupChild {
    fn from(addon: InputGroupAddon) -> Self {
        Self::Addon(addon)
    }
}

impl InputGroup {
    /// Creates an empty group.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the control or an addon. The group places each addon by its align.
    pub fn child(mut self, child: impl Into<InputGroupChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds controls or addons.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<InputGroupChild>>,
    ) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }

    /// Keeps the unfocused border and drops the focus ring, for the search field inside the
    /// list of a combobox.
    pub(crate) fn in_combobox_content(mut self, inside: bool) -> Self {
        self.in_combobox_content = inside;
        self
    }
}

impl Default for InputGroupInput {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl InputGroupInput {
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

    /// Disables the input and dims the whole group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the group as invalid, like shadcn `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl Default for InputGroupTextarea {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl InputGroupTextarea {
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

    /// Disables the textarea and dims the whole group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the group as invalid, like shadcn `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Forwards to [`Textarea::submit_on_enter`].
    pub fn submit_on_enter(mut self, submit: bool) -> Self {
        self.submit_on_enter = submit;
        self
    }
}

impl InputGroupAddon {
    /// Creates an empty addon before the control.
    pub fn new() -> Self {
        Self::default()
    }

    /// Places the addon before, after, above or below the control.
    pub fn align(mut self, align: InputGroupAddonAlign) -> Self {
        self.align = align;
        self
    }
}

impl Default for InputGroupButton {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl InputGroupButton {
    /// Creates a ghost, extra small button identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            variant: ButtonVariant::Ghost,
            size: InputGroupButtonSize::default(),
            disabled: false,
            expanded: false,
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the visual style.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: InputGroupButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Disables the button: muted look and no click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the button as the trigger of an open popup (aria-expanded).
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Sets the click handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl InputGroupText {
    /// Creates empty text.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for InputGroup {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let joint = take_joint(cx);
        let theme = cx.theme().clone();
        let (control, invalid, disabled) = control_flags(&self.children);
        let layout = layout(control, &addon_aligns(&self.children));
        let handle = self
            .children
            .iter_mut()
            .find_map(|child| child.resolve_state(window, cx));
        let focused = handle
            .as_ref()
            .is_some_and(|handle| handle.is_focused(window));
        let colors = colors(
            shows_focus(focused, self.in_combobox_content),
            invalid,
            disabled,
            &theme,
        );
        let mut root = base(&layout, colors, disabled, &theme)
            .when_some(joint, |root, joint| joint.apply(root));
        root.style().refine(&self.style);
        let focus = handle.filter(|_| !disabled);
        root.children(
            ordered(self.children)
                .into_iter()
                .map(|child| child.into_any(&layout, focus.clone(), &theme)),
        )
        .when_some(colors.ring, |root, ring| {
            root.child(invalid_ring(ring, theme.radius_lg))
        })
    }
}

impl RenderOnce for InputGroupButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        report(cx, AddonChild::Button);
        let metrics = metrics(self.size, cx.theme());
        let button = Button::new()
            .id(self.id)
            .variant(self.variant)
            .disabled(self.disabled)
            .expanded(self.expanded)
            .on_click(prevent_focus(self.on_click));
        let button = match inherited_foreground(self.variant, cx.theme()) {
            Some(foreground) => button.idle_foreground(foreground),
            None => button,
        };
        let mut button = sized(button, &metrics);
        button.style().refine(&self.style);
        button.children(self.children)
    }
}

impl RenderOnce for InputGroupText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut root = div()
            .flex()
            .items_center()
            .gap_2()
            .text_size(theme.text_sm)
            .text_color(theme.muted_foreground);
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

/// The kind of control of a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Input,
    Textarea,
}

/// How the group lays out: a column with block addons, a height that follows the content,
/// and the padding the input gets next to its addons.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GroupLayout {
    column: bool,
    auto_height: bool,
    input_padding: Edges<Option<Pixels>>,
}

/// The group layout for its control and the aligns of its addons.
fn layout(control: Option<Control>, aligns: &[InputGroupAddonAlign]) -> GroupLayout {
    let has = |align| aligns.contains(&align);
    let column = has(InputGroupAddonAlign::BlockStart) || has(InputGroupAddonAlign::BlockEnd);
    let input = control == Some(Control::Input);
    let pad = |present: bool, value: f32| (input && present).then(|| px(value));
    GroupLayout {
        column,
        auto_height: column || control == Some(Control::Textarea),
        input_padding: Edges {
            top: pad(has(InputGroupAddonAlign::BlockEnd), 12.),
            right: pad(has(InputGroupAddonAlign::InlineEnd), 6.),
            bottom: pad(has(InputGroupAddonAlign::BlockStart), 12.),
            left: pad(has(InputGroupAddonAlign::InlineStart), 6.),
        },
    }
}

/// The kind, `invalid` and `disabled` of the first control.
fn control_flags(children: &[InputGroupChild]) -> (Option<Control>, bool, bool) {
    children
        .iter()
        .find_map(|child| match child {
            InputGroupChild::Input(input) => {
                Some((Some(Control::Input), input.invalid, input.disabled))
            }
            InputGroupChild::Textarea(textarea) => {
                Some((Some(Control::Textarea), textarea.invalid, textarea.disabled))
            }
            InputGroupChild::Addon(_) => None,
        })
        .unwrap_or((None, false, false))
}

fn addon_aligns(children: &[InputGroupChild]) -> Vec<InputGroupAddonAlign> {
    children
        .iter()
        .filter_map(|child| match child {
            InputGroupChild::Addon(addon) => Some(addon.align),
            _ => None,
        })
        .collect()
}

/// The place of a child: start addons, then the control, then end addons.
fn rank(child: &InputGroupChild) -> u8 {
    match child {
        InputGroupChild::Addon(addon) => match addon.align {
            InputGroupAddonAlign::InlineStart | InputGroupAddonAlign::BlockStart => 0,
            InputGroupAddonAlign::InlineEnd | InputGroupAddonAlign::BlockEnd => 2,
        },
        InputGroupChild::Input(_) | InputGroupChild::Textarea(_) => 1,
    }
}

/// The children in their place, keeping the source order within a place.
fn ordered(mut children: Vec<InputGroupChild>) -> Vec<InputGroupChild> {
    children.sort_by_key(rank);
    children
}

/// Whether the box shows the focus of its control: not inside the list of a combobox.
fn shows_focus(focused: bool, in_combobox_content: bool) -> bool {
    focused && !in_combobox_content
}

/// The box colors: those of an `Input`, except that an invalid border is always
/// `theme.destructive`.
fn colors(focused: bool, invalid: bool, disabled: bool, theme: &Theme) -> InputColors {
    let colors = input::colors(focused, invalid, disabled, theme);
    if invalid {
        InputColors {
            border: theme.destructive,
            ..colors
        }
    } else {
        colors
    }
}

fn base(layout: &GroupLayout, colors: InputColors, disabled: bool, theme: &Theme) -> Div {
    div()
        .relative()
        .flex()
        .items_center()
        .w_full()
        .min_w_0()
        .when(!layout.auto_height, |root| root.h(px(32.)))
        .when(layout.column, |root| root.flex_col())
        .rounded(theme.radius_lg)
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .when(disabled, |root| root.opacity(0.5))
}

impl InputGroupChild {
    /// Gives a control without state the one kept for its id, and returns its focus handle.
    /// Returns None for an addon.
    fn resolve_state(&mut self, window: &mut Window, cx: &mut App) -> Option<FocusHandle> {
        match self {
            Self::Input(input) => {
                let state = input.state.get_or_insert_with(|| {
                    window.use_keyed_state(input.id.clone(), cx, |_, cx| InputState::new(cx))
                });
                Some(state.read(cx).focus_handle(cx))
            }
            Self::Textarea(textarea) => {
                let state = textarea.state.get_or_insert_with(|| {
                    window.use_keyed_state(textarea.id.clone(), cx, |_, cx| TextareaState::new(cx))
                });
                Some(state.read(cx).focus_handle(cx))
            }
            Self::Addon(_) => None,
        }
    }

    fn into_any(
        self,
        layout: &GroupLayout,
        focus: Option<FocusHandle>,
        theme: &Theme,
    ) -> AnyElement {
        match self {
            Self::Input(input) => input.into_input(layout).into_any_element(),
            Self::Textarea(textarea) => textarea.into_textarea().into_any_element(),
            Self::Addon(addon) => addon.into_box(focus, theme).into_any_element(),
        }
    }
}

impl InputGroupInput {
    /// The bare input that fills the row, with the padding next to its addons, then the user
    /// style. In a column it keeps its 32px height: a zero flex basis would size it by its
    /// content.
    fn into_input(self, layout: &GroupLayout) -> Input {
        let padding = layout.input_padding;
        let mut input = Input::new()
            .id(self.id)
            .placeholder(self.placeholder)
            .input_type(self.input_type)
            .disabled(self.disabled)
            .invalid(self.invalid)
            .bare(true)
            .when_some(self.state.as_ref(), |input, state| input.state(state))
            .when(!layout.column, |input| input.flex_1())
            .when_some(padding.top, |input, top| input.pt(top))
            .when_some(padding.right, |input, right| input.pr(right))
            .when_some(padding.bottom, |input, bottom| input.pb(bottom))
            .when_some(padding.left, |input, left| input.pl(left));
        input.style().refine(&self.style);
        input
    }
}

impl InputGroupTextarea {
    /// The bare textarea that fills the group, then the user style.
    fn into_textarea(self) -> Textarea {
        let mut textarea = Textarea::new()
            .id(self.id)
            .placeholder(self.placeholder)
            .disabled(self.disabled)
            .invalid(self.invalid)
            .submit_on_enter(self.submit_on_enter)
            .bare(true)
            .when_some(self.state.as_ref(), |textarea, state| textarea.state(state))
            .flex_1();
        textarea.style().refine(&self.style);
        textarea
    }
}

impl InputGroupAddon {
    /// The addon div, wrapped in the box that moves it next to a button or a Kbd. A left
    /// click that no button took focuses `focus`.
    fn into_box(self, focus: Option<FocusHandle>, theme: &Theme) -> AddonBox {
        let mut addon = aligned(addon_base(theme), self.align, &self.style);
        addon.style().refine(&self.style);
        let addon = addon
            .children(self.children)
            .when_some(focus, |addon, handle| {
                addon.on_mouse_up(MouseButton::Left, move |_, window, _| {
                    if !window.default_prevented() {
                        window.focus(&handle);
                    }
                })
            });
        AddonBox::new(self.align, addon.into_any_element())
    }
}

/// Muted 14px medium content, 8px apart, with 6px above and below.
fn addon_base(theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .cursor(CursorStyle::IBeam)
        .gap_2()
        .py_1p5()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.muted_foreground)
        .border_color(theme.border)
}

/// The padding of an align. A block addon with a border on the side of the control gets
/// 8px on that side.
fn aligned(addon: Div, align: InputGroupAddonAlign, style: &StyleRefinement) -> Div {
    match align {
        InputGroupAddonAlign::InlineStart => addon.pl_2(),
        InputGroupAddonAlign::InlineEnd => addon.pr_2(),
        InputGroupAddonAlign::BlockStart => addon
            .w_full()
            .justify_start()
            .px_2p5()
            .pt_2()
            .when(style.border_widths.bottom.is_some(), |addon| addon.pb_2()),
        InputGroupAddonAlign::BlockEnd => addon
            .w_full()
            .justify_start()
            .px_2p5()
            .pb_2()
            .when(style.border_widths.top.is_some(), |addon| addon.pt_2()),
    }
}

/// Dimensions of an [`InputGroupButton`] size.
#[derive(Debug, PartialEq)]
struct GroupButtonMetrics {
    height: Pixels,
    width: Option<Pixels>,
    padding_x: Pixels,
    gap: Pixels,
    radius: Pixels,
}

/// The nova dimensions of each size. `Small` keeps those of a default button.
fn metrics(size: InputGroupButtonSize, theme: &Theme) -> GroupButtonMetrics {
    let small_radius = theme.radius_lg - px(3.);
    let (height, width, padding_x, gap, radius) = match size {
        InputGroupButtonSize::ExtraSmall => (px(24.), None, px(6.), px(4.), small_radius),
        InputGroupButtonSize::Small => (px(32.), None, px(10.), px(8.), theme.radius_lg),
        InputGroupButtonSize::IconExtraSmall => {
            (px(24.), Some(px(24.)), px(0.), px(8.), small_radius)
        }
        InputGroupButtonSize::IconSmall => {
            (px(32.), Some(px(32.)), px(0.), px(8.), theme.radius_lg)
        }
    };
    GroupButtonMetrics {
        height,
        width,
        padding_x,
        gap,
        radius,
    }
}

/// The addon text color that a nova ghost or outline button inherits: those variants have no
/// text color of their own until they are hovered.
fn inherited_foreground(variant: ButtonVariant, theme: &Theme) -> Option<Hsla> {
    matches!(variant, ButtonVariant::Ghost | ButtonVariant::Outline)
        .then_some(theme.muted_foreground)
}

fn sized(button: Button, metrics: &GroupButtonMetrics) -> Button {
    button
        .h(metrics.height)
        .when_some(metrics.width, |button, width| button.w(width))
        .px(metrics.padding_x)
        .gap(metrics.gap)
        .rounded(metrics.radius)
        .cursor_default()
}

/// The click handler of the button: it keeps the addon from focusing the control, then
/// calls `handler`.
fn prevent_focus(
    handler: Option<ClickHandler>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| {
        window.prevent_default();
        if let Some(handler) = &handler {
            handler(event, window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::transparent_black;

    use super::*;
    use crate::theme::ThemeMode;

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
                dark.destructive,
                Some(dark.destructive.opacity(0.4)),
            ),
            (
                false,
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
        assert_eq!(dark.mode(), ThemeMode::Dark);
    }

    #[test]
    fn ghost_and_outline_buttons_inherit_the_muted_addon_color() {
        let theme = Theme::light();
        let cases = [
            (ButtonVariant::Ghost, Some(theme.muted_foreground)),
            (ButtonVariant::Outline, Some(theme.muted_foreground)),
            (ButtonVariant::Secondary, None),
            (ButtonVariant::Primary, None),
        ];
        for (variant, foreground) in cases {
            assert_eq!(
                inherited_foreground(variant, &theme),
                foreground,
                "{variant:?}"
            );
        }
    }

    #[test]
    fn in_combobox_content_is_stored_and_ignores_focus() {
        assert!(!InputGroup::new().in_combobox_content);
        assert!(
            InputGroup::new()
                .in_combobox_content(true)
                .in_combobox_content
        );
        assert!(shows_focus(true, false));
        assert!(!shows_focus(true, true));
        assert!(!shows_focus(false, false));
        assert!(!shows_focus(false, true));
    }

    #[test]
    fn input_setters_store_values() {
        let input = InputGroupInput::new()
            .id("url")
            .placeholder("Search...")
            .input_type(InputType::Password)
            .disabled(true)
            .invalid(true)
            .pl_0p5();
        assert_eq!(input.id, ElementId::Name("url".into()));
        assert_eq!(input.placeholder, SharedString::from("Search..."));
        assert_eq!(input.input_type, InputType::Password);
        assert!(input.disabled);
        assert!(input.invalid);
        assert!(input.style.padding.left.is_some());
        assert!(InputGroupInput::new().state.is_none());
    }

    #[test]
    fn textarea_setters_store_values() {
        let textarea = InputGroupTextarea::new()
            .id("message")
            .placeholder("Enter your message")
            .disabled(true)
            .invalid(true)
            .submit_on_enter(true)
            .min_h(px(200.));
        assert_eq!(textarea.id, ElementId::Name("message".into()));
        assert_eq!(
            textarea.placeholder,
            SharedString::from("Enter your message")
        );
        assert!(textarea.disabled);
        assert!(textarea.invalid);
        assert!(textarea.submit_on_enter);
        assert!(textarea.style.min_size.height.is_some());
        assert!(InputGroupTextarea::new().state.is_none());
        assert!(!InputGroupTextarea::new().submit_on_enter);
    }

    #[test]
    fn addon_defaults_to_inline_start() {
        assert_eq!(
            InputGroupAddon::new().align,
            InputGroupAddonAlign::InlineStart
        );
        let addon = InputGroupAddon::new()
            .align(InputGroupAddonAlign::BlockEnd)
            .child("USD");
        assert_eq!(addon.align, InputGroupAddonAlign::BlockEnd);
        assert_eq!(addon.children.len(), 1);
    }

    #[test]
    fn children_are_ordered_by_align() {
        let addon = |align| InputGroupChild::from(InputGroupAddon::new().align(align));
        let children = vec![
            addon(InputGroupAddonAlign::BlockEnd),
            InputGroupChild::from(InputGroupTextarea::new()),
            addon(InputGroupAddonAlign::InlineEnd),
            addon(InputGroupAddonAlign::BlockStart),
            addon(InputGroupAddonAlign::InlineStart),
        ];
        let ranks: Vec<u8> = ordered(children).iter().map(rank).collect();
        assert_eq!(ranks, vec![0, 0, 1, 2, 2]);
        let aligns: Vec<_> = ordered(vec![
            addon(InputGroupAddonAlign::BlockEnd),
            addon(InputGroupAddonAlign::InlineEnd),
        ])
        .iter()
        .filter_map(|child| match child {
            InputGroupChild::Addon(addon) => Some(addon.align),
            _ => None,
        })
        .collect();
        assert_eq!(
            aligns,
            vec![
                InputGroupAddonAlign::BlockEnd,
                InputGroupAddonAlign::InlineEnd
            ]
        );
    }

    #[test]
    fn layout_follows_the_control_and_addon_aligns() {
        let none = Edges::default();
        let row = layout(Some(Control::Input), &[]);
        assert_eq!(
            row,
            GroupLayout {
                column: false,
                auto_height: false,
                input_padding: none
            }
        );
        let inline = layout(
            Some(Control::Input),
            &[
                InputGroupAddonAlign::InlineStart,
                InputGroupAddonAlign::InlineEnd,
            ],
        );
        assert!(!inline.column && !inline.auto_height);
        assert_eq!(inline.input_padding.left, Some(px(6.)));
        assert_eq!(inline.input_padding.right, Some(px(6.)));
        let block_end = layout(Some(Control::Input), &[InputGroupAddonAlign::BlockEnd]);
        assert!(block_end.column && block_end.auto_height);
        assert_eq!(block_end.input_padding.top, Some(px(12.)));
        assert_eq!(block_end.input_padding.bottom, None);
        let block_start = layout(Some(Control::Input), &[InputGroupAddonAlign::BlockStart]);
        assert_eq!(block_start.input_padding.bottom, Some(px(12.)));
        let textarea = layout(Some(Control::Textarea), &[InputGroupAddonAlign::BlockEnd]);
        assert!(textarea.column && textarea.auto_height);
        assert_eq!(textarea.input_padding, none);
        let alone = layout(Some(Control::Textarea), &[]);
        assert!(!alone.column && alone.auto_height);
    }

    #[test]
    fn layout_reads_the_control() {
        assert_eq!(control_flags(&[]), (None, false, false));
        let children = [
            InputGroupChild::from(InputGroupAddon::new()),
            InputGroupChild::from(InputGroupInput::new().invalid(true)),
            InputGroupChild::from(InputGroupTextarea::new().disabled(true)),
        ];
        assert_eq!(
            control_flags(&children),
            (Some(Control::Input), true, false)
        );
        let textarea = [InputGroupChild::from(
            InputGroupTextarea::new().disabled(true),
        )];
        assert_eq!(
            control_flags(&textarea),
            (Some(Control::Textarea), false, true)
        );
    }

    #[test]
    fn text_holds_its_children() {
        let text = InputGroupText::new().child("USD").child("!");
        assert_eq!(text.children.len(), 2);
    }

    #[test]
    fn button_defaults() {
        let button = InputGroupButton::new();
        assert_eq!(button.variant, ButtonVariant::Ghost);
        assert_eq!(button.size, InputGroupButtonSize::ExtraSmall);
        assert!(!button.disabled);
        assert!(!button.expanded);
        assert!(button.on_click.is_none());
    }

    #[test]
    fn button_setters_store_values() {
        let button = InputGroupButton::new()
            .id("copy")
            .variant(ButtonVariant::Secondary)
            .size(InputGroupButtonSize::IconSmall)
            .disabled(true)
            .expanded(true)
            .on_click(|_, _, _| {})
            .child("Go");
        assert_eq!(button.id, ElementId::Name("copy".into()));
        assert_eq!(button.variant, ButtonVariant::Secondary);
        assert_eq!(button.size, InputGroupButtonSize::IconSmall);
        assert!(button.disabled);
        assert!(button.expanded);
        assert!(button.on_click.is_some());
        assert_eq!(button.children.len(), 1);
    }

    #[test]
    fn button_metrics_follow_nova() {
        let theme = Theme::light();
        let small = theme.radius_lg - px(3.);
        let cases = [
            (InputGroupButtonSize::ExtraSmall, 24., None, 6., 4., small),
            (
                InputGroupButtonSize::Small,
                32.,
                None,
                10.,
                8.,
                theme.radius_lg,
            ),
            (
                InputGroupButtonSize::IconExtraSmall,
                24.,
                Some(24.),
                0.,
                8.,
                small,
            ),
            (
                InputGroupButtonSize::IconSmall,
                32.,
                Some(32.),
                0.,
                8.,
                theme.radius_lg,
            ),
        ];
        for (size, height, width, padding_x, gap, radius) in cases {
            assert_eq!(
                metrics(size, &theme),
                GroupButtonMetrics {
                    height: px(height),
                    width: width.map(px),
                    padding_x: px(padding_x),
                    gap: px(gap),
                    radius
                },
                "{size:?}"
            );
        }
    }
}
