//! shadcn `<NativeSelect>`: a styled select with a list of options.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, BoxShadow, Div, ElementId, Entity, FocusHandle, FontWeight, Hsla, MouseButton,
    Pixels, SharedString, Size, Stateful, StyleRefinement, Window, anchored, black, deferred, div,
    point, prelude::*, px, transparent_black,
};

use crate::{
    icon::{Icon, IconName},
    theme::{ActiveTheme, Theme, ThemeMode},
};

mod popup;

use popup::{PopupEvent, PopupState, send};

gpui::actions!(native_select, [Close]);

const KEY_CONTEXT: &str = "NativeSelect";

/// Binds the Escape key that closes an open list.
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([gpui::KeyBinding::new("escape", Close, Some(KEY_CONTEXT))]);
}

/// Height, vertical padding and radius of a [`NativeSelect`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeSelectSize {
    #[default]
    Default,
    Small,
}

/// A child of a [`NativeSelect`]: an option or a group of options.
pub enum NativeSelectChild {
    Option(NativeSelectOption),
    Group(NativeSelectOptGroup),
}

impl From<NativeSelectOption> for NativeSelectChild {
    fn from(option: NativeSelectOption) -> Self {
        Self::Option(option)
    }
}

impl From<NativeSelectOptGroup> for NativeSelectChild {
    fn from(group: NativeSelectOptGroup) -> Self {
        Self::Group(group)
    }
}

type ChangeHandler = dyn Fn(SharedString, &mut Window, &mut App);

/// A select. Its value is controlled: keep `value` in your view and update it in
/// [`NativeSelect::on_change`]. A click on the trigger opens the list of its options.
/// Its id defaults to the call site of [`NativeSelect::new`].
#[derive(IntoElement)]
pub struct NativeSelect {
    id: ElementId,
    value: SharedString,
    size: NativeSelectSize,
    disabled: bool,
    invalid: bool,
    calendar_caption: bool,
    on_change: Option<Rc<ChangeHandler>>,
    style: StyleRefinement,
    children: Vec<NativeSelectChild>,
}

/// An option of a [`NativeSelect`]: a value and the label shown for it.
#[derive(Default)]
pub struct NativeSelectOption {
    value: SharedString,
    label: SharedString,
    disabled: bool,
}

/// A labeled group of options of a [`NativeSelect`].
#[derive(Default)]
pub struct NativeSelectOptGroup {
    label: SharedString,
    disabled: bool,
    options: Vec<NativeSelectOption>,
}

impl_styled!(NativeSelect);

impl Default for NativeSelect {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl NativeSelect {
    /// A default-sized select with value "", identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            value: SharedString::default(),
            size: NativeSelectSize::default(),
            disabled: false,
            invalid: false,
            calendar_caption: false,
            on_change: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id, which also keys the open state of the list.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// The value of the selected option.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Sets the size. shadcn names it size, so it hides `Styled::size`, like `Button::size`.
    pub fn size(mut self, size: NativeSelectSize) -> Self {
        self.size = size;
        self
    }

    /// Disables the select: half opacity, and a click does not open the list.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the select as invalid, like shadcn `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Draws the trigger as the caption dropdown of a `Calendar`: a bordered label with a small
    /// chevron, ringed while the list is open. The list scrolls when it is taller than the window.
    pub(crate) fn calendar_caption(mut self) -> Self {
        self.calendar_caption = true;
        self
    }

    /// Called with the value of the option the user picks.
    pub fn on_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Adds an option or a group.
    pub fn child(mut self, child: impl Into<NativeSelectChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds options or groups.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<NativeSelectChild>>,
    ) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl NativeSelectOption {
    /// Creates an enabled option with an empty value and label.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the value reported to [`NativeSelect::on_change`] when the option is picked.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Disables the option: half opacity, and it cannot be picked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the label. A text child in `markup!` calls it:
    /// `<NativeSelectOption value="todo">"Todo"</NativeSelectOption>`.
    pub fn child(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl NativeSelectOptGroup {
    /// Creates an enabled group without label and options.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the label shown above the options.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Disables the label and every option of the group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Adds an option.
    pub fn child(mut self, option: NativeSelectOption) -> Self {
        self.options.push(option);
        self
    }

    /// Adds options.
    pub fn children(mut self, options: impl IntoIterator<Item = NativeSelectOption>) -> Self {
        self.options.extend(options);
        self
    }
}

impl RenderOnce for NativeSelect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| PopupState::new(cx));
        let open = state.read(cx).open && !self.disabled;
        let rows = rows(&self.children);
        let selected = selected_index(&rows, &self.value);
        let mut root = div()
            .relative()
            .flex()
            .when(self.disabled, |root| root.opacity(0.5));
        root.style().refine(&self.style);
        let colors = colors(self.invalid, &theme);
        let metrics = metrics(self.size, &theme);
        let trigger = if self.calendar_caption {
            self.caption_trigger(&rows, selected, &state, open, &theme)
        } else {
            self.trigger(&rows, &state, colors, metrics, &theme)
        };
        root.child(trigger)
            .when_some(colors.ring, |root, ring| {
                root.child(invalid_ring(ring, metrics.radius))
            })
            .when(self.calendar_caption && open, |root| {
                root.child(invalid_ring(theme.ring.opacity(0.5), theme.radius_md))
            })
            .when(!self.calendar_caption, |root| root.child(chevron(&theme)))
            .when(open, |root| {
                let handle = state.read(cx).handle.clone();
                let list = list(
                    &self.id,
                    rows,
                    selected,
                    &state,
                    &handle,
                    self.on_change,
                    &theme,
                );
                let list = if self.calendar_caption {
                    scrolling(list, &self.id, &state, window.viewport_size(), cx)
                } else {
                    list.into_any_element()
                };
                root.child(list_placement(list))
                    .child(outside_click_catcher(&state, window.viewport_size()))
            })
    }
}

impl NativeSelect {
    fn trigger(
        &self,
        rows: &[Row],
        state: &Entity<PopupState>,
        colors: NativeSelectColors,
        metrics: NativeSelectMetrics,
        theme: &Theme,
    ) -> Stateful<Div> {
        let trigger = div()
            .id(self.id.clone())
            .flex()
            .items_center()
            .w_full()
            .h(metrics.height)
            .py(metrics.padding_y)
            .pl_2p5()
            .pr_8()
            .border_1()
            .border_color(colors.border)
            .bg(colors.background)
            .rounded(metrics.radius)
            .text_size(theme.text_sm)
            .line_height(px(20.))
            .text_color(theme.foreground)
            .whitespace_nowrap()
            .cursor_default()
            .child(trigger_labels(rows, &self.value));
        if self.disabled {
            return trigger;
        }
        let state = state.clone();
        trigger
            .when_some(colors.hover_background, |trigger, hover| {
                trigger.hover(move |style| style.bg(hover))
            })
            .on_click(move |_, window, cx| send(&state, PopupEvent::TriggerClicked, window, cx))
    }
}

impl NativeSelect {
    /// The nova calendar caption label: `h-6 pr-1 pl-1.5 gap-1 border border-input
    /// rounded-(--cell-radius) text-sm font-medium`, with a 14px muted chevron after the label,
    /// and `border-ring` while the list is open.
    fn caption_trigger(
        &self,
        rows: &[Row],
        selected: Option<usize>,
        state: &Entity<PopupState>,
        open: bool,
        theme: &Theme,
    ) -> Stateful<Div> {
        let trigger = div()
            .id(self.id.clone())
            .flex()
            .items_center()
            .gap_1()
            .h(px(24.))
            .pl_1p5()
            .pr_1()
            .border_1()
            .border_color(if open { theme.ring } else { theme.input })
            .rounded(theme.radius_md)
            .text_size(theme.text_sm)
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.foreground)
            .whitespace_nowrap()
            .cursor_default()
            .children(selected_label(rows, &self.value))
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(px(14.))
                    .text_color(theme.muted_foreground),
            );
        if self.disabled {
            return trigger;
        }
        let state = state.clone();
        trigger.on_click(move |_, window, cx| {
            send(&state, PopupEvent::TriggerClicked, window, cx);
            if let Some(ix) = selected.filter(|_| state.read(cx).open) {
                state.read(cx).scroll.scroll_to_item(ix);
            }
        })
    }
}

/// The list, at most as high as the window, scrolling its rows.
fn scrolling(
    list: Div,
    id: &ElementId,
    state: &Entity<PopupState>,
    viewport: Size<Pixels>,
    cx: &App,
) -> AnyElement {
    list.id(ElementId::NamedChild(Box::new(id.clone()), "list".into()))
        .max_h(viewport.height - px(10.))
        .overflow_y_scroll()
        .track_scroll(&state.read(cx).scroll)
        .into_any_element()
}

/// A row of the list: the label of a group, or an option.
#[derive(Clone, Debug, PartialEq)]
enum Row {
    Label {
        label: SharedString,
        disabled: bool,
    },
    Option {
        value: SharedString,
        label: SharedString,
        disabled: bool,
    },
}

/// The rows of the list, in order: a group gives its label and then its options, which are
/// disabled when the group is.
fn rows(children: &[NativeSelectChild]) -> Vec<Row> {
    let option_row = |option: &NativeSelectOption, group_disabled: bool| Row::Option {
        value: option.value.clone(),
        label: option.label.clone(),
        disabled: option.disabled || group_disabled,
    };
    let mut rows = Vec::new();
    for child in children {
        match child {
            NativeSelectChild::Option(option) => rows.push(option_row(option, false)),
            NativeSelectChild::Group(group) => {
                rows.push(Row::Label {
                    label: group.label.clone(),
                    disabled: group.disabled,
                });
                rows.extend(
                    group
                        .options
                        .iter()
                        .map(|option| option_row(option, group.disabled)),
                );
            }
        }
    }
    rows
}

/// The index of the selected row: the first option whose value is `value`, or else the first
/// option, like a browser select. `None` without options.
fn selected_index(rows: &[Row], value: &SharedString) -> Option<usize> {
    let is_option = |row: &Row| matches!(row, Row::Option { .. });
    rows.iter()
        .position(|row| matches!(row, Row::Option { value: option, .. } if option == value))
        .or_else(|| rows.iter().position(is_option))
}

/// The label the trigger shows for `value`.
fn selected_label(rows: &[Row], value: &SharedString) -> Option<SharedString> {
    selected_index(rows, value).and_then(|ix| option_label(&rows[ix]))
}

fn option_label(row: &Row) -> Option<SharedString> {
    match row {
        Row::Option { label, .. } => Some(label.clone()),
        Row::Label { .. } => None,
    }
}

/// The label of the selected option, above every option label in a row of no height, so the
/// trigger is as wide as its widest option, like a browser select.
fn trigger_labels(rows: &[Row], value: &SharedString) -> Div {
    div()
        .flex()
        .flex_col()
        .children(selected_label(rows, value))
        .children(
            rows.iter()
                .filter_map(option_label)
                .map(|label| div().h(px(0.)).overflow_hidden().child(label)),
        )
}

fn chevron(theme: &Theme) -> Div {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .right_2p5()
        .flex()
        .items_center()
        .child(Icon::new(IconName::ChevronDown).text_color(theme.muted_foreground))
}

/// Places the list below the trigger, kept inside the window.
fn list_placement(list: impl IntoElement) -> Div {
    div()
        .absolute()
        .top_full()
        .left_0()
        .child(deferred(anchored().snap_to_window_with_margin(px(5.)).child(list)).with_priority(2))
}

/// A transparent layer over the window, below the list: a mouse down on it closes the list.
fn outside_click_catcher(state: &Entity<PopupState>, viewport: Size<Pixels>) -> AnyElement {
    let close = |state: Entity<PopupState>| {
        move |_: &gpui::MouseDownEvent, window: &mut Window, cx: &mut App| {
            send(&state, PopupEvent::ClickedOutside, window, cx)
        }
    };
    let layer = div()
        .w(viewport.width)
        .h(viewport.height)
        .occlude()
        .on_mouse_down(MouseButton::Left, close(state.clone()))
        .on_mouse_down(MouseButton::Right, close(state.clone()));
    deferred(anchored().position(point(px(0.), px(0.))).child(layer))
        .with_priority(1)
        .into_any_element()
}

fn list(
    id: &ElementId,
    rows: Vec<Row>,
    selected: Option<usize>,
    state: &Entity<PopupState>,
    handle: &FocusHandle,
    on_change: Option<Rc<ChangeHandler>>,
    theme: &Theme,
) -> Div {
    let escape = state.clone();
    let rendered = rows.into_iter().enumerate().map(|(ix, row)| match row {
        Row::Label { label, disabled } => label_row(label, disabled, theme),
        Row::Option {
            value,
            label,
            disabled,
        } => {
            let choose =
                (!disabled).then(|| choose_handler(state, value.clone(), on_change.clone()));
            option_row(id, value, label, selected == Some(ix), choose, theme)
        }
    });
    div()
        .occlude()
        .mt_1()
        .min_w(px(144.))
        .flex()
        .flex_col()
        .p_1()
        .bg(theme.popover)
        .text_color(theme.popover_foreground)
        .rounded(theme.radius_lg)
        .shadow(list_shadow(theme))
        .key_context(KEY_CONTEXT)
        .track_focus(handle)
        .on_action(move |_: &Close, window, cx| send(&escape, PopupEvent::Escape, window, cx))
        .children(rendered)
}

type ChooseHandler = Box<dyn Fn(&mut Window, &mut App)>;

/// Closes the list and reports `value`.
fn choose_handler(
    state: &Entity<PopupState>,
    value: SharedString,
    on_change: Option<Rc<ChangeHandler>>,
) -> ChooseHandler {
    let state = state.clone();
    Box::new(move |window: &mut Window, cx: &mut App| {
        send(&state, PopupEvent::OptionChosen, window, cx);
        if let Some(on_change) = &on_change {
            on_change(value.clone(), window, cx);
        }
    })
}

fn label_row(label: SharedString, disabled: bool, theme: &Theme) -> AnyElement {
    div()
        .px_1p5()
        .py_1()
        .text_size(theme.text_xs)
        .line_height(px(16.))
        .text_color(theme.muted_foreground)
        .whitespace_nowrap()
        .when(disabled, |row| row.opacity(0.5))
        .child(label)
        .into_any_element()
}

fn option_row(
    id: &ElementId,
    value: SharedString,
    label: SharedString,
    selected: bool,
    choose: Option<ChooseHandler>,
    theme: &Theme,
) -> AnyElement {
    let row = div()
        .id(ElementId::NamedChild(Box::new(id.clone()), value))
        .relative()
        .flex()
        .items_center()
        .gap_1p5()
        .rounded(theme.radius_md)
        .py_1()
        .pr_8()
        .pl_1p5()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .whitespace_nowrap()
        .child(label)
        .when(selected, |row| row.child(check_indicator()));
    match choose {
        Some(choose) => {
            let (accent, accent_foreground) = (theme.accent, theme.accent_foreground);
            row.hover(move |style| style.bg(accent).text_color(accent_foreground))
                .on_click(move |_, window, cx| choose(window, cx))
                .into_any_element()
        }
        None => row.opacity(0.5).into_any_element(),
    }
}

fn check_indicator() -> Div {
    div()
        .absolute()
        .right_2()
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .child(Icon::new(IconName::Check))
}

/// `ring-3` in `color` around a trigger with corners of `radius`. It is a 3px border outside
/// the trigger and not a box shadow, which GPUI also paints under the translucent background.
pub(crate) fn invalid_ring(color: Hsla, radius: Pixels) -> Div {
    let width = px(3.);
    div()
        .absolute()
        .top(-width)
        .bottom(-width)
        .left(-width)
        .right(-width)
        .border(width)
        .border_color(color)
        .rounded(radius + width)
}

/// `ring-1 ring-foreground/10 shadow-md` of the list.
pub(crate) fn list_shadow(theme: &Theme) -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: theme.foreground.opacity(0.1),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(1.),
        },
        BoxShadow {
            color: black().opacity(0.1),
            offset: point(px(0.), px(4.)),
            blur_radius: px(6.),
            spread_radius: px(-1.),
        },
        BoxShadow {
            color: black().opacity(0.1),
            offset: point(px(0.), px(2.)),
            blur_radius: px(4.),
            spread_radius: px(-2.),
        },
    ]
}

/// Colors of the trigger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NativeSelectColors {
    pub(crate) background: Hsla,
    pub(crate) hover_background: Option<Hsla>,
    pub(crate) border: Hsla,
    pub(crate) ring: Option<Hsla>,
}

/// The trigger colors: transparent in light mode, `input/30` with an `input/50` hover in dark
/// mode, and a destructive border and ring when invalid.
pub(crate) fn colors(invalid: bool, theme: &Theme) -> NativeSelectColors {
    let dark = theme.mode() == ThemeMode::Dark;
    let (background, hover_background) = if dark {
        (theme.input.opacity(0.3), Some(theme.input.opacity(0.5)))
    } else {
        (transparent_black(), None)
    };
    let (border, ring) = match (invalid, dark) {
        (false, _) => (theme.input, None),
        (true, false) => (theme.destructive, Some(theme.destructive.opacity(0.2))),
        (true, true) => (
            theme.destructive.opacity(0.5),
            Some(theme.destructive.opacity(0.4)),
        ),
    };
    NativeSelectColors {
        background,
        hover_background,
        border,
        ring,
    }
}

/// Height, vertical padding and radius of the trigger.
#[derive(Clone, Copy, Debug, PartialEq)]
struct NativeSelectMetrics {
    height: Pixels,
    padding_y: Pixels,
    radius: Pixels,
}

/// `h-8 py-1 rounded-lg`, and `h-7 py-0.5 rounded-[min(var(--radius-md),10px)]` when small.
fn metrics(size: NativeSelectSize, theme: &Theme) -> NativeSelectMetrics {
    match size {
        NativeSelectSize::Default => NativeSelectMetrics {
            height: px(32.),
            padding_y: px(4.),
            radius: theme.radius_lg,
        },
        NativeSelectSize::Small => NativeSelectMetrics {
            height: px(28.),
            padding_y: px(2.),
            radius: theme.radius_md.min(px(10.)),
        },
    }
}

#[cfg(test)]
mod tests {
    use gpui::Styled;

    use super::*;

    fn option(value: &'static str, label: &'static str) -> NativeSelectOption {
        NativeSelectOption::new().value(value).child(label)
    }

    fn option_row(value: &'static str, label: &'static str, disabled: bool) -> Row {
        Row::Option {
            value: value.into(),
            label: label.into(),
            disabled,
        }
    }

    #[test]
    fn setters_store_values() {
        let select = NativeSelect::new()
            .id("status")
            .value("todo")
            .size(NativeSelectSize::Small)
            .disabled(true)
            .invalid(true)
            .on_change(|_, _, _| {})
            .child(option("todo", "Todo"))
            .children([NativeSelectOptGroup::new()])
            .mt_2();
        assert_eq!(select.id, ElementId::Name("status".into()));
        assert_eq!(select.value, SharedString::from("todo"));
        assert_eq!(select.size, NativeSelectSize::Small);
        assert!(select.disabled);
        assert!(select.invalid);
        assert!(select.on_change.is_some());
        assert_eq!(select.children.len(), 2);
        assert!(select.style.margin.top.is_some());

        let option = NativeSelectOption::new()
            .value("a")
            .disabled(true)
            .child("A");
        assert_eq!(option.value, SharedString::from("a"));
        assert_eq!(option.label, SharedString::from("A"));
        assert!(option.disabled);

        let group = NativeSelectOptGroup::new()
            .label("Fruits")
            .disabled(true)
            .child(NativeSelectOption::new())
            .children([NativeSelectOption::new()]);
        assert_eq!(group.label, SharedString::from("Fruits"));
        assert!(group.disabled);
        assert_eq!(group.options.len(), 2);
    }

    #[gpui::test]
    fn calendar_caption_select_is_24px_high(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| CaptionHarness);
        cx.run_until_parked();
        let bounds = cx
            .debug_bounds("caption")
            .expect("caption was not rendered");
        assert_eq!(bounds.size.height, px(24.));
    }

    /// A window with a calendar caption select of two options.
    struct CaptionHarness;

    impl gpui::Render for CaptionHarness {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().flex().items_start().child(
                div().debug_selector(|| "caption".into()).child(
                    NativeSelect::new()
                        .calendar_caption()
                        .value("1")
                        .child(option("1", "Jan"))
                        .child(option("2", "Feb")),
                ),
            )
        }
    }

    #[test]
    fn defaults() {
        let select = NativeSelect::new();
        assert_eq!(select.value, SharedString::default());
        assert_eq!(select.size, NativeSelectSize::Default);
        assert!(!select.disabled);
        assert!(!select.invalid);
        assert!(select.on_change.is_none());
        assert!(select.children.is_empty());
    }

    #[test]
    fn selected_label_matches_value_or_falls_back_to_first_option() {
        let rows = rows(&[
            option("", "Select status").into(),
            option("todo", "Todo").into(),
        ]);
        assert_eq!(
            selected_label(&rows, &"todo".into()),
            Some(SharedString::from("Todo"))
        );
        assert_eq!(
            selected_label(&rows, &"missing".into()),
            Some(SharedString::from("Select status"))
        );
        assert_eq!(
            selected_label(&rows, &"".into()),
            Some(SharedString::from("Select status"))
        );
        assert_eq!(selected_label(&[], &"".into()), None);
    }

    #[test]
    fn rows_flatten_groups_and_inherit_disabled() {
        let children: Vec<NativeSelectChild> = vec![
            option("", "Pick").into(),
            NativeSelectOptGroup::new()
                .label("Fruits")
                .disabled(true)
                .child(option("apple", "Apple"))
                .into(),
            NativeSelectOptGroup::new()
                .label("Vegetables")
                .child(option("leek", "Leek").disabled(true))
                .child(option("kale", "Kale"))
                .into(),
        ];
        assert_eq!(
            rows(&children),
            vec![
                option_row("", "Pick", false),
                Row::Label {
                    label: "Fruits".into(),
                    disabled: true
                },
                option_row("apple", "Apple", true),
                Row::Label {
                    label: "Vegetables".into(),
                    disabled: false
                },
                option_row("leek", "Leek", true),
                option_row("kale", "Kale", false),
            ]
        );
    }

    #[test]
    fn colors_follow_mode_and_invalid_state() {
        let (light, dark) = (Theme::light(), Theme::dark());
        assert_eq!(
            colors(false, &light),
            NativeSelectColors {
                background: transparent_black(),
                hover_background: None,
                border: light.input,
                ring: None,
            }
        );
        assert_eq!(
            colors(false, &dark),
            NativeSelectColors {
                background: dark.input.opacity(0.3),
                hover_background: Some(dark.input.opacity(0.5)),
                border: dark.input,
                ring: None,
            }
        );
        assert_eq!(
            colors(true, &light),
            NativeSelectColors {
                background: transparent_black(),
                hover_background: None,
                border: light.destructive,
                ring: Some(light.destructive.opacity(0.2)),
            }
        );
        assert_eq!(
            colors(true, &dark),
            NativeSelectColors {
                background: dark.input.opacity(0.3),
                hover_background: Some(dark.input.opacity(0.5)),
                border: dark.destructive.opacity(0.5),
                ring: Some(dark.destructive.opacity(0.4)),
            }
        );
    }

    #[test]
    fn size_metrics_follow_nova() {
        let theme = Theme::light();
        assert_eq!(
            metrics(NativeSelectSize::Default, &theme),
            NativeSelectMetrics {
                height: px(32.),
                padding_y: px(4.),
                radius: px(10.),
            }
        );
        assert_eq!(
            metrics(NativeSelectSize::Small, &theme),
            NativeSelectMetrics {
                height: px(28.),
                padding_y: px(2.),
                radius: px(8.),
            }
        );
    }
}
