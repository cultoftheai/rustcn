//! shadcn `<Tabs>`.

use std::{panic::Location, rc::Rc};

use gpui::{
    AlignSelf, AnyElement, App, Div, ElementId, FocusHandle, FontWeight, Hsla, SharedString,
    Stateful, StyleRefinement, Window, div, prelude::*, px, transparent_black,
};

use crate::{
    focus::{Arrows, Roving, focus_ring, focusable, item_handles, on_press, shows_ring, tab_stop},
    theme::{ActiveTheme, Theme, ThemeMode},
};

/// Direction of a [`Tabs`]: the list above the content, or the list beside it.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabsOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Visual style of a [`TabsList`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabsListVariant {
    #[default]
    Default,
    Line,
}

type ChangeHandler = dyn Fn(SharedString, &mut Window, &mut App);

/// A child of [`Tabs`]: the list of triggers or a content panel.
pub enum TabsChild {
    List(TabsList),
    Content(TabsContent),
}

impl From<TabsList> for TabsChild {
    fn from(list: TabsList) -> Self {
        Self::List(list)
    }
}

impl From<TabsContent> for TabsChild {
    fn from(content: TabsContent) -> Self {
        Self::Content(content)
    }
}

/// A set of panels shown one at a time. The active panel is the `value` the caller passes; a
/// click on a trigger reports its value to [`Tabs::on_change`].
/// Its id defaults to the call site of [`Tabs::new`].
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    value: SharedString,
    orientation: TabsOrientation,
    on_change: Option<Rc<ChangeHandler>>,
    style: StyleRefinement,
    children: Vec<TabsChild>,
}

/// The row (or column) of [`TabsTrigger`]s of a [`Tabs`].
#[derive(Default)]
pub struct TabsList {
    variant: TabsListVariant,
    style: StyleRefinement,
    triggers: Vec<TabsTrigger>,
}

/// A button of a [`TabsList`] that selects the content with the same value.
#[derive(Default)]
pub struct TabsTrigger {
    value: SharedString,
    disabled: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The panel of a [`Tabs`] shown while its value is the value of the tabs.
#[derive(Default)]
pub struct TabsContent {
    value: SharedString,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Tabs, TabsList, TabsTrigger, TabsContent);
impl_parent_element!(TabsTrigger, TabsContent);

impl Default for Tabs {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Tabs {
    /// Creates horizontal tabs without children and with an empty value, identified by their
    /// call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            value: SharedString::default(),
            orientation: TabsOrientation::default(),
            on_change: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the value of the active tab.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Sets the direction of the tabs.
    pub fn orientation(mut self, orientation: TabsOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the handler called with the value of an inactive trigger when it is clicked.
    pub fn on_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Adds the list or a content panel.
    pub fn child(mut self, child: impl Into<TabsChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds lists or content panels.
    pub fn children(mut self, children: impl IntoIterator<Item = impl Into<TabsChild>>) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let mut root = root(self.id.clone(), self.orientation);
        root.style().refine(&self.style);
        let selection = Selection {
            value: self.value,
            orientation: self.orientation,
            on_change: self.on_change,
        };
        let children: Vec<AnyElement> = self
            .children
            .into_iter()
            .enumerate()
            .filter_map(|(ix, child)| {
                let key = ElementId::NamedChild(Box::new(self.id.clone()), ix.to_string().into());
                child.render(&key, &theme, &selection, window, cx)
            })
            .collect();
        root.children(children)
    }
}

impl TabsChild {
    /// The list, with the focus handles of its triggers kept under `key`, or the content when
    /// it is the active one.
    fn render(
        self,
        key: &ElementId,
        theme: &Theme,
        selection: &Selection,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        match self {
            Self::List(list) => {
                let handles = item_handles(key, list.triggers.len(), window, cx);
                Some(list.render(handles, theme, selection, window, cx))
            }
            Self::Content(content) => {
                (content.value == selection.value).then(|| content.render(theme))
            }
        }
    }
}

impl TabsList {
    /// Creates a list without triggers, in the default variant.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the visual style.
    pub fn variant(mut self, variant: TabsListVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Adds a trigger.
    pub fn child(mut self, trigger: TabsTrigger) -> Self {
        self.triggers.push(trigger);
        self
    }

    /// Adds triggers.
    pub fn children(mut self, triggers: impl IntoIterator<Item = TabsTrigger>) -> Self {
        self.triggers.extend(triggers);
        self
    }

    fn render(
        self,
        handles: Vec<FocusHandle>,
        theme: &Theme,
        selection: &Selection,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let mut list = list(self.variant, selection.orientation, theme);
        list.style().refine(&self.style);
        let roving = self.roving(handles.clone(), selection.orientation);
        let active = self
            .triggers
            .iter()
            .position(|trigger| trigger.value == selection.value);
        let stop = tab_stop(&roving.enabled, active);
        let activate = selection.activate_handler(&self.triggers);
        let variant = self.variant;
        let triggers: Vec<AnyElement> = self
            .triggers
            .into_iter()
            .zip(handles)
            .enumerate()
            .map(|(ix, (trigger, handle))| {
                let focus = handle.tab_stop(stop == Some(ix));
                let ring = !trigger.disabled && shows_ring(&focus, window, cx);
                trigger.render(variant, focus, ring, theme, selection)
            })
            .collect();
        roving
            .keys(list, activate)
            .children(triggers)
            .into_any_element()
    }

    /// The arrow keys of the orientation, Home and End: they move the focus between the
    /// enabled triggers.
    fn roving(&self, handles: Vec<FocusHandle>, orientation: TabsOrientation) -> Roving {
        Roving {
            handles,
            enabled: self
                .triggers
                .iter()
                .map(|trigger| !trigger.disabled)
                .collect(),
            arrows: match orientation {
                TabsOrientation::Horizontal => Arrows::Horizontal,
                TabsOrientation::Vertical => Arrows::Vertical,
            },
        }
    }
}

impl TabsTrigger {
    /// Creates an enabled trigger with an empty value.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the value of the content that the trigger selects.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Disables the trigger: half opacity, no hover and no click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn render(
        self,
        variant: TabsListVariant,
        focus: FocusHandle,
        ring: bool,
        theme: &Theme,
        selection: &Selection,
    ) -> AnyElement {
        let active = self.value == selection.value;
        let colors = trigger_colors(variant, active, theme);
        let base = oriented(
            trigger(self.value.clone(), &colors, theme),
            selection.orientation,
        );
        let select = (!active)
            .then(|| selection.on_change.clone())
            .flatten()
            .map(|on_change| select_handler(self.value, on_change));
        let mut trigger = if self.disabled {
            base.opacity(0.5).cursor_default()
        } else {
            interactive(focusable(base, &focus), &colors, select)
        };
        trigger.style().refine(&self.style);
        trigger
            .children(self.children)
            .when(colors.indicator, |trigger| {
                trigger.child(indicator(selection.orientation, theme))
            })
            .when(ring, |trigger| {
                trigger.child(focus_ring(theme.radius_md, theme))
            })
            .into_any_element()
    }
}

impl TabsContent {
    /// Creates a content panel with an empty value.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the value of the trigger that shows this content.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    fn render(self, theme: &Theme) -> AnyElement {
        let mut content = div().flex_1().text_size(theme.text_sm).line_height(px(20.));
        content.style().refine(&self.style);
        content.children(self.children).into_any_element()
    }
}

/// What every part needs to know about its [`Tabs`]: the active value, the direction and the
/// change handler.
struct Selection {
    value: SharedString,
    orientation: TabsOrientation,
    on_change: Option<Rc<ChangeHandler>>,
}

/// Colors of a trigger in a list variant, active or not.
#[derive(Debug, PartialEq)]
struct TriggerColors {
    background: Hsla,
    text: Hsla,
    hover_text: Hsla,
    border: Hsla,
    shadow: bool,
    indicator: bool,
}

type SelectHandler = Box<dyn Fn(&mut Window, &mut App)>;

impl Selection {
    /// Reports the value of the trigger at an index unless it is the active one.
    fn activate_handler(
        &self,
        triggers: &[TabsTrigger],
    ) -> impl Fn(usize, &mut Window, &mut App) + 'static {
        let values: Vec<SharedString> = triggers
            .iter()
            .map(|trigger| trigger.value.clone())
            .collect();
        let (value, on_change) = (self.value.clone(), self.on_change.clone());
        move |ix, window, cx| {
            if let Some(on_change) = on_change.as_ref().filter(|_| values[ix] != value) {
                on_change(values[ix].clone(), window, cx);
            }
        }
    }
}

fn root(id: ElementId, orientation: TabsOrientation) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .gap_2()
        .when(orientation == TabsOrientation::Horizontal, |root| {
            root.flex_col()
        })
}

fn list(variant: TabsListVariant, orientation: TabsOrientation, theme: &Theme) -> Div {
    let mut list = div();
    list.style().align_self = Some(AlignSelf::FlexStart);
    list.flex()
        .items_center()
        .justify_center()
        .text_color(theme.muted_foreground)
        .rounded(theme.radius_lg)
        .p(px(3.))
        .bg(list_background(variant, theme))
        .map(|list| match orientation {
            TabsOrientation::Horizontal => list.h(px(32.)),
            TabsOrientation::Vertical => list.flex_col(),
        })
        .when(variant == TabsListVariant::Line, |list| {
            list.gap_1().rounded(px(0.))
        })
}

/// The list background: `muted` in the default variant, none in the line variant.
fn list_background(variant: TabsListVariant, theme: &Theme) -> Hsla {
    match variant {
        TabsListVariant::Default => theme.muted,
        TabsListVariant::Line => transparent_black(),
    }
}

/// The nova trigger colors: muted text while inactive; while active, the background color and
/// a shadow in the default variant, a line below in the line variant.
fn trigger_colors(variant: TabsListVariant, active: bool, theme: &Theme) -> TriggerColors {
    let dark = theme.mode() == ThemeMode::Dark;
    let inactive_text = if dark {
        theme.muted_foreground
    } else {
        theme.foreground.opacity(0.6)
    };
    let base = TriggerColors {
        background: transparent_black(),
        text: inactive_text,
        hover_text: theme.foreground,
        border: transparent_black(),
        shadow: false,
        indicator: false,
    };
    match (active, variant) {
        (false, _) => base,
        (true, TabsListVariant::Line) => TriggerColors {
            text: theme.foreground,
            indicator: true,
            ..base
        },
        (true, TabsListVariant::Default) if dark => TriggerColors {
            background: theme.input.opacity(0.3),
            text: theme.foreground,
            border: theme.input,
            shadow: true,
            ..base
        },
        (true, TabsListVariant::Default) => TriggerColors {
            background: theme.background,
            text: theme.foreground,
            shadow: true,
            ..base
        },
    }
}

fn trigger(value: SharedString, colors: &TriggerColors, theme: &Theme) -> Stateful<Div> {
    div()
        .id(ElementId::Name(value))
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .gap_1p5()
        .rounded(theme.radius_md)
        .border_1()
        .border_color(colors.border)
        .px_1p5()
        .py_0p5()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(colors.text)
        .bg(colors.background)
        .when(colors.shadow, |trigger| trigger.shadow_sm())
}

/// Horizontal triggers share the list width and fill its height; vertical triggers fill its
/// width and align their label to the start.
fn oriented(trigger: Stateful<Div>, orientation: TabsOrientation) -> Stateful<Div> {
    match orientation {
        TabsOrientation::Horizontal => trigger.h(px(25.)).flex_1(),
        TabsOrientation::Vertical => trigger.w_full().justify_start(),
    }
}

fn select_handler(value: SharedString, on_change: Rc<ChangeHandler>) -> SelectHandler {
    Box::new(move |window: &mut Window, cx: &mut App| on_change(value.clone(), window, cx))
}

fn interactive(
    trigger: Stateful<Div>,
    colors: &TriggerColors,
    select: Option<SelectHandler>,
) -> Stateful<Div> {
    let hover_text = colors.hover_text;
    trigger
        .hover(move |style| style.text_color(hover_text))
        .when_some(select, |trigger, select| {
            on_press(trigger.cursor_pointer(), true, select)
        })
}

/// The 2px line of the active trigger of a line list: below it, or on its right when vertical.
fn indicator(orientation: TabsOrientation, theme: &Theme) -> Div {
    let line = div().absolute().bg(theme.foreground);
    match orientation {
        TabsOrientation::Horizontal => line.left_0().right_0().bottom(px(-5.)).h(px(2.)),
        TabsOrientation::Vertical => line.top_0().bottom_0().right(px(-4.)).w(px(2.)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let tabs = Tabs::new()
            .id("tabs")
            .value("a")
            .orientation(TabsOrientation::Vertical)
            .on_change(|_, _, _| {})
            .child(TabsList::new())
            .children([TabsContent::new(), TabsContent::new()]);
        assert_eq!(tabs.id, ElementId::Name("tabs".into()));
        assert_eq!(tabs.value, SharedString::from("a"));
        assert_eq!(tabs.orientation, TabsOrientation::Vertical);
        assert!(tabs.on_change.is_some());
        assert_eq!(tabs.children.len(), 3);

        let list = TabsList::new()
            .variant(TabsListVariant::Line)
            .child(TabsTrigger::new())
            .children([TabsTrigger::new()]);
        assert_eq!(list.variant, TabsListVariant::Line);
        assert_eq!(list.triggers.len(), 2);

        let trigger = TabsTrigger::new().value("a").disabled(true).child("A");
        assert_eq!(trigger.value, SharedString::from("a"));
        assert!(trigger.disabled);
        assert_eq!(trigger.children.len(), 1);

        let content = TabsContent::new().value("a").child("Body");
        assert_eq!(content.value, SharedString::from("a"));
        assert_eq!(content.children.len(), 1);
    }

    #[test]
    fn defaults() {
        let tabs = Tabs::new();
        assert_eq!(tabs.value, SharedString::default());
        assert_eq!(tabs.orientation, TabsOrientation::Horizontal);
        assert!(tabs.on_change.is_none());
        assert_eq!(TabsList::new().variant, TabsListVariant::Default);
        assert!(!TabsTrigger::new().disabled);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let (first, second) = (Tabs::new(), Tabs::new());
        assert!(matches!(first.id, ElementId::CodeLocation(_)));
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn list_background_follows_variant() {
        let theme = Theme::light();
        assert_eq!(
            list_background(TabsListVariant::Default, &theme),
            theme.muted
        );
        assert_eq!(
            list_background(TabsListVariant::Line, &theme),
            transparent_black()
        );
    }

    #[test]
    fn trigger_colors_use_theme_tokens() {
        let none = transparent_black();
        for theme in [Theme::light(), Theme::dark()] {
            let dark = theme.mode() == ThemeMode::Dark;
            let inactive_text = if dark {
                theme.muted_foreground
            } else {
                theme.foreground.opacity(0.6)
            };
            let (active_background, active_border) = if dark {
                (theme.input.opacity(0.3), theme.input)
            } else {
                (theme.background, none)
            };
            let colors = |background, text, border, shadow, indicator| TriggerColors {
                background,
                text,
                hover_text: theme.foreground,
                border,
                shadow,
                indicator,
            };
            let cases = [
                (
                    TabsListVariant::Default,
                    false,
                    colors(none, inactive_text, none, false, false),
                ),
                (
                    TabsListVariant::Line,
                    false,
                    colors(none, inactive_text, none, false, false),
                ),
                (
                    TabsListVariant::Default,
                    true,
                    colors(
                        active_background,
                        theme.foreground,
                        active_border,
                        true,
                        false,
                    ),
                ),
                (
                    TabsListVariant::Line,
                    true,
                    colors(none, theme.foreground, none, false, true),
                ),
            ];
            for (variant, active, expected) in cases {
                assert_eq!(
                    trigger_colors(variant, active, &theme),
                    expected,
                    "{variant:?} active={active} dark={dark}"
                );
            }
        }
    }
}
