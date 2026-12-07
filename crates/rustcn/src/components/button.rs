//! shadcn `<Button>`.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FocusHandle, FontWeight, Hsla, Pixels, Stateful,
    StyleRefinement, Window, div, prelude::*, px, transparent_black,
};

use crate::{
    components::{button_group::take_joint, spinner::Spinner},
    focus::{Enter, Space, focus_handle, focus_ring, focusable, shows_ring},
    hover::{hover_state, track_hover},
    icon::{Icon, IconName},
    theme::{ActiveTheme, Theme, ThemeMode},
};

/// Visual style of a [`Button`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

/// Height, padding and text size of a [`Button`]. The `Icon*` sizes are squares for an icon only.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    ExtraSmall,
    Small,
    #[default]
    Medium,
    Large,
    IconExtraSmall,
    IconSmall,
    Icon,
    IconLarge,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A clickable button. Its id defaults to the call site of [`Button::new`];
/// set [`Button::id`] when creating buttons in a loop.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    expanded: bool,
    icon_start: Option<IconName>,
    icon_end: Option<IconName>,
    spinner_start: Option<Spinner>,
    spinner_end: Option<Spinner>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Button);
impl_parent_element!(Button);

impl Default for Button {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Button {
    /// Creates a primary, medium button identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            disabled: false,
            expanded: false,
            icon_start: None,
            icon_end: None,
            spinner_start: None,
            spinner_end: None,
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
    pub fn size(mut self, size: ButtonSize) -> Self {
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

    /// Shows an icon before the label, with less padding on that side.
    pub fn icon_start(mut self, icon: IconName) -> Self {
        self.icon_start = Some(icon);
        self
    }

    /// Shows an icon after the label, with less padding on that side.
    pub fn icon_end(mut self, icon: IconName) -> Self {
        self.icon_end = Some(icon);
        self
    }

    /// Shows a spinner before the label, with less padding on that side.
    pub fn spinner_start(mut self, spinner: Spinner) -> Self {
        self.spinner_start = Some(spinner);
        self
    }

    /// Shows a spinner after the label, with less padding on that side.
    pub fn spinner_end(mut self, spinner: Spinner) -> Self {
        self.spinner_end = Some(spinner);
        self
    }

    /// Sets the click handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let joint = take_joint(cx);
        let focus = (!self.disabled).then(|| focus_handle(&self.id, window, cx));
        let ring = focus
            .as_ref()
            .is_some_and(|handle| shows_ring(handle, window, cx));
        let theme = cx.theme();
        let colors = ButtonColors::new(self.variant, theme);
        let colors = if self.expanded {
            colors.expanded(self.variant, theme)
        } else {
            colors
        };
        let metrics = metrics(self.size, theme);
        let sides = padding(
            &metrics,
            self.icon_start.is_some() || self.spinner_start.is_some(),
            self.icon_end.is_some() || self.spinner_end.is_some(),
        );
        let id = self.id.clone();
        let ring = ring.then(|| focus_ring(metrics.radius, theme));
        let base = sized(base(self.id, &colors), &metrics, sides)
            .when_some(joint, |base, joint| joint.apply(base));
        let mut root = match focus {
            None => base.opacity(0.5),
            Some(handle) => {
                let base = underline_on_hover(base, &id, colors.hover_underline, window, cx);
                interactive(base, &handle, &colors, self.on_click)
            }
        };
        refine_style(&mut root, &self.style);
        root.children(self.icon_start.map(|icon| sized_icon(icon, &metrics)))
            .children(self.spinner_start)
            .children(self.children)
            .children(self.spinner_end)
            .children(self.icon_end.map(|icon| sized_icon(icon, &metrics)))
            .children(ring)
    }
}

/// Colors of a button variant. A `None` foreground inherits the text color of the parent,
/// like the nova outline and ghost variants, which set a text color only on hover.
struct ButtonColors {
    background: Hsla,
    foreground: Option<Hsla>,
    border: Hsla,
    hover_background: Hsla,
    hover_foreground: Option<Hsla>,
    hover_underline: bool,
}

impl ButtonColors {
    fn new(variant: ButtonVariant, theme: &Theme) -> Self {
        let dark = theme.mode() == ThemeMode::Dark;
        let filled = |background: Hsla, foreground: Hsla, hover_background: Hsla| Self {
            background,
            foreground: Some(foreground),
            border: transparent_black(),
            hover_background,
            hover_foreground: None,
            hover_underline: false,
        };
        match variant {
            ButtonVariant::Primary => filled(
                theme.primary,
                theme.primary_foreground,
                theme.primary.opacity(0.8),
            ),
            ButtonVariant::Secondary => filled(
                theme.secondary,
                theme.secondary_foreground,
                theme.secondary.blend(theme.foreground.opacity(0.05)),
            ),
            ButtonVariant::Destructive => {
                let (background, hover) = if dark { (0.2, 0.3) } else { (0.1, 0.2) };
                filled(
                    theme.destructive.opacity(background),
                    theme.destructive,
                    theme.destructive.opacity(hover),
                )
            }
            ButtonVariant::Outline if dark => Self {
                border: theme.input,
                ..inheriting(theme.input.opacity(0.3), theme.input.opacity(0.5), theme)
            },
            ButtonVariant::Outline => Self {
                border: theme.border,
                ..inheriting(theme.background, theme.muted, theme)
            },
            ButtonVariant::Ghost => {
                let hover = if dark {
                    theme.muted.opacity(0.5)
                } else {
                    theme.muted
                };
                inheriting(transparent_black(), hover, theme)
            }
            ButtonVariant::Link => Self {
                hover_underline: true,
                ..filled(transparent_black(), theme.primary, transparent_black())
            },
        }
    }

    /// The colors while the button is the trigger of an open popup: outline (light only) and
    /// ghost buttons turn muted, outline and ghost text turns foreground, secondary buttons
    /// keep their colors.
    fn expanded(self, variant: ButtonVariant, theme: &Theme) -> Self {
        let dark = theme.mode() == ThemeMode::Dark;
        let (background, foreground) = match variant {
            ButtonVariant::Ghost => (theme.muted, theme.foreground),
            ButtonVariant::Outline if dark => (self.background, theme.foreground),
            ButtonVariant::Outline => (theme.muted, theme.foreground),
            ButtonVariant::Secondary => (theme.secondary, theme.secondary_foreground),
            _ => return self,
        };
        Self {
            background,
            foreground: Some(foreground),
            ..self
        }
    }
}

/// Colors with no text color of their own: the button inherits the text color of its parent
/// and turns foreground on hover.
fn inheriting(background: Hsla, hover_background: Hsla, theme: &Theme) -> ButtonColors {
    ButtonColors {
        background,
        foreground: None,
        border: transparent_black(),
        hover_background,
        hover_foreground: Some(theme.foreground),
        hover_underline: false,
    }
}

/// Dimensions of a button size.
#[derive(Debug, PartialEq)]
struct ButtonMetrics {
    height: Pixels,
    width: Option<Pixels>,
    padding_x: Pixels,
    icon_padding: Pixels,
    gap: Pixels,
    radius: Pixels,
    text_size: Pixels,
    icon_size: Pixels,
}

/// The nova dimensions of each size.
fn metrics(size: ButtonSize, theme: &Theme) -> ButtonMetrics {
    let small_icon = |icon_size: Pixels, metrics: ButtonMetrics| ButtonMetrics {
        icon_size,
        ..metrics
    };
    match size {
        ButtonSize::ExtraSmall => small_icon(
            px(12.),
            labeled(
                px(24.),
                px(8.),
                px(6.),
                px(4.),
                theme.radius_md,
                theme.text_xs,
            ),
        ),
        ButtonSize::Small => small_icon(
            px(14.),
            labeled(px(28.), px(10.), px(6.), px(4.), theme.radius_md, px(12.8)),
        ),
        ButtonSize::Medium => labeled(
            px(32.),
            px(10.),
            px(8.),
            px(6.),
            theme.radius_lg,
            theme.text_sm,
        ),
        ButtonSize::Large => labeled(
            px(36.),
            px(10.),
            px(8.),
            px(6.),
            theme.radius_lg,
            theme.text_sm,
        ),
        ButtonSize::IconExtraSmall => small_icon(px(12.), square(px(24.), theme.radius_md, theme)),
        ButtonSize::IconSmall => square(px(28.), theme.radius_md, theme),
        ButtonSize::Icon => square(px(32.), theme.radius_lg, theme),
        ButtonSize::IconLarge => square(px(36.), theme.radius_lg, theme),
    }
}

/// Dimensions of a button with a label and 16px icons.
fn labeled(
    height: Pixels,
    padding_x: Pixels,
    icon_padding: Pixels,
    gap: Pixels,
    radius: Pixels,
    text_size: Pixels,
) -> ButtonMetrics {
    ButtonMetrics {
        height,
        width: None,
        padding_x,
        icon_padding,
        gap,
        radius,
        text_size,
        icon_size: px(16.),
    }
}

/// Dimensions of a square button for a 16px icon only.
fn square(side: Pixels, radius: Pixels, theme: &Theme) -> ButtonMetrics {
    ButtonMetrics {
        width: Some(side),
        padding_x: px(0.),
        icon_padding: px(0.),
        gap: px(0.),
        ..labeled(side, px(0.), px(0.), px(0.), radius, theme.text_sm)
    }
}

/// The left and right padding: smaller on the side of an icon.
fn padding(metrics: &ButtonMetrics, icon_start: bool, icon_end: bool) -> (Pixels, Pixels) {
    let side = |icon: bool| {
        if icon {
            metrics.icon_padding
        } else {
            metrics.padding_x
        }
    };
    (side(icon_start), side(icon_end))
}

fn base(id: ElementId, colors: &ButtonColors) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .when_some(colors.foreground, |button, color| button.text_color(color))
        .font_weight(FontWeight::MEDIUM)
}

fn sized(
    button: Stateful<Div>,
    metrics: &ButtonMetrics,
    (left, right): (Pixels, Pixels),
) -> Stateful<Div> {
    button
        .h(metrics.height)
        .when_some(metrics.width, |button, width| button.w(width))
        .pl(left)
        .pr(right)
        .gap(metrics.gap)
        .rounded(metrics.radius)
        .text_size(metrics.text_size)
}

/// Applies the user style after the base styles. GPUI replaces the whole text style of an
/// element on refine, so a user `font_weight` or `text_color` would drop the button text
/// size: the user text properties are merged into the base ones instead.
pub(crate) fn refine_style(root: &mut Stateful<Div>, style: &StyleRefinement) {
    let mut text = root.style().text.clone().unwrap_or_default();
    if let Some(user_text) = &style.text {
        text.refine(user_text);
    }
    root.style().refine(style);
    root.style().text = Some(text);
}

fn sized_icon(icon: IconName, metrics: &ButtonMetrics) -> Icon {
    Icon::new(icon).size(metrics.icon_size)
}

/// `button`, with the element `id`, underlined while hovered when `hover_underline` is set
/// (the link variant). The hover is tracked in state: a `hover` style cannot underline text.
fn underline_on_hover(
    button: Stateful<Div>,
    id: &ElementId,
    hover_underline: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    if !hover_underline {
        return button;
    }
    let state = hover_state(id, window, cx);
    let hovered = *state.read(cx);
    track_hover(button, state).when(hovered, |button| button.underline())
}

/// Focusable with hover and active styles, clicked by the pointer, Enter and Space.
fn interactive(
    button: Stateful<Div>,
    handle: &FocusHandle,
    colors: &ButtonColors,
    on_click: Option<ClickHandler>,
) -> Stateful<Div> {
    let (hover_background, hover_foreground) = (colors.hover_background, colors.hover_foreground);
    focusable(button, handle)
        .hover(move |style| {
            let style = style.bg(hover_background);
            match hover_foreground {
                Some(color) => style.text_color(color),
                None => style,
            }
        })
        .active(|style| style.top(px(1.)))
        .when_some(on_click, clickable)
}

/// Calls `handler` on a click, and with a keyboard click event on Enter and Space.
fn clickable(button: Stateful<Div>, handler: ClickHandler) -> Stateful<Div> {
    let (enter, space) = (handler.clone(), handler.clone());
    button
        .on_click(move |event, window, cx| handler(event, window, cx))
        .on_action(move |_: &Enter, window, cx| enter(&ClickEvent::default(), window, cx))
        .on_action(move |_: &Space, window, cx| space(&ClickEvent::default(), window, cx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let button = Button::new()
            .id("save")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Large)
            .disabled(true)
            .expanded(true)
            .icon_start(IconName::GitBranch)
            .icon_end(IconName::GitFork)
            .spinner_start(Spinner::new())
            .spinner_end(Spinner::new())
            .on_click(|_, _, _| {});
        assert_eq!(button.id, ElementId::Name("save".into()));
        assert_eq!(button.variant, ButtonVariant::Ghost);
        assert_eq!(button.size, ButtonSize::Large);
        assert!(button.disabled);
        assert!(button.expanded);
        assert_eq!(button.icon_start, Some(IconName::GitBranch));
        assert_eq!(button.icon_end, Some(IconName::GitFork));
        assert!(button.spinner_start.is_some());
        assert!(button.spinner_end.is_some());
        assert!(button.on_click.is_some());
    }

    #[test]
    fn defaults() {
        let button = Button::new().child("Save");
        assert_eq!(button.variant, ButtonVariant::Primary);
        assert_eq!(button.size, ButtonSize::Medium);
        assert!(!button.disabled);
        assert!(button.spinner_start.is_none());
        assert!(button.spinner_end.is_none());
        assert_eq!(button.children.len(), 1);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = Button::new();
        let second = Button::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn variant_colors_use_theme_tokens() {
        let light = Theme::light();
        let dark = Theme::dark();
        let none = transparent_black();
        let cases = [
            (
                &light,
                ButtonVariant::Primary,
                light.primary,
                Some(light.primary_foreground),
                none,
                light.primary.opacity(0.8),
            ),
            (
                &light,
                ButtonVariant::Secondary,
                light.secondary,
                Some(light.secondary_foreground),
                none,
                light.secondary.blend(light.foreground.opacity(0.05)),
            ),
            (
                &light,
                ButtonVariant::Destructive,
                light.destructive.opacity(0.1),
                Some(light.destructive),
                none,
                light.destructive.opacity(0.2),
            ),
            (
                &dark,
                ButtonVariant::Destructive,
                dark.destructive.opacity(0.2),
                Some(dark.destructive),
                none,
                dark.destructive.opacity(0.3),
            ),
            (
                &light,
                ButtonVariant::Outline,
                light.background,
                None,
                light.border,
                light.muted,
            ),
            (
                &dark,
                ButtonVariant::Outline,
                dark.input.opacity(0.3),
                None,
                dark.input,
                dark.input.opacity(0.5),
            ),
            (&light, ButtonVariant::Ghost, none, None, none, light.muted),
            (
                &dark,
                ButtonVariant::Ghost,
                none,
                None,
                none,
                dark.muted.opacity(0.5),
            ),
            (
                &light,
                ButtonVariant::Link,
                none,
                Some(light.primary),
                none,
                none,
            ),
        ];
        for (theme, variant, background, foreground, border, hover) in cases {
            let colors = ButtonColors::new(variant, theme);
            assert_eq!(
                (
                    colors.background,
                    colors.foreground,
                    colors.border,
                    colors.hover_background
                ),
                (background, foreground, border, hover),
                "{variant:?} {:?}",
                theme.mode()
            );
            assert_eq!(colors.hover_underline, variant == ButtonVariant::Link);
        }
    }

    #[test]
    fn outline_and_ghost_inherit_the_text_color_and_turn_foreground_on_hover() {
        for theme in [Theme::light(), Theme::dark()] {
            for variant in [
                ButtonVariant::Primary,
                ButtonVariant::Secondary,
                ButtonVariant::Destructive,
                ButtonVariant::Outline,
                ButtonVariant::Ghost,
                ButtonVariant::Link,
            ] {
                let colors = ButtonColors::new(variant, &theme);
                let inherits = matches!(variant, ButtonVariant::Outline | ButtonVariant::Ghost);
                assert_eq!(colors.foreground.is_none(), inherits, "{variant:?}");
                assert_eq!(
                    colors.hover_foreground,
                    inherits.then_some(theme.foreground),
                    "{variant:?}"
                );
            }
        }
    }

    #[test]
    fn expanded_colors_use_muted_for_outline_and_ghost() {
        let light = Theme::light();
        let dark = Theme::dark();
        let cases = [
            (
                &light,
                ButtonVariant::Outline,
                light.muted,
                light.foreground,
            ),
            (&light, ButtonVariant::Ghost, light.muted, light.foreground),
            (&dark, ButtonVariant::Ghost, dark.muted, dark.foreground),
            (
                &dark,
                ButtonVariant::Outline,
                dark.input.opacity(0.3),
                dark.foreground,
            ),
            (
                &light,
                ButtonVariant::Secondary,
                light.secondary,
                light.secondary_foreground,
            ),
            (
                &light,
                ButtonVariant::Primary,
                light.primary,
                light.primary_foreground,
            ),
        ];
        for (theme, variant, background, foreground) in cases {
            let colors = ButtonColors::new(variant, theme).expanded(variant, theme);
            assert_eq!(
                (colors.background, colors.foreground),
                (background, Some(foreground)),
                "{variant:?} {:?}",
                theme.mode()
            );
        }
    }

    #[test]
    fn size_metrics_follow_nova() {
        let theme = Theme::light();
        let cases = [
            (
                ButtonSize::ExtraSmall,
                24.,
                None,
                8.,
                4.,
                theme.radius_md,
                theme.text_xs,
                12.,
            ),
            (
                ButtonSize::Small,
                28.,
                None,
                10.,
                4.,
                theme.radius_md,
                px(12.8),
                14.,
            ),
            (
                ButtonSize::Medium,
                32.,
                None,
                10.,
                6.,
                theme.radius_lg,
                theme.text_sm,
                16.,
            ),
            (
                ButtonSize::Large,
                36.,
                None,
                10.,
                6.,
                theme.radius_lg,
                theme.text_sm,
                16.,
            ),
            (
                ButtonSize::IconExtraSmall,
                24.,
                Some(24.),
                0.,
                0.,
                theme.radius_md,
                theme.text_sm,
                12.,
            ),
            (
                ButtonSize::IconSmall,
                28.,
                Some(28.),
                0.,
                0.,
                theme.radius_md,
                theme.text_sm,
                16.,
            ),
            (
                ButtonSize::Icon,
                32.,
                Some(32.),
                0.,
                0.,
                theme.radius_lg,
                theme.text_sm,
                16.,
            ),
            (
                ButtonSize::IconLarge,
                36.,
                Some(36.),
                0.,
                0.,
                theme.radius_lg,
                theme.text_sm,
                16.,
            ),
        ];
        for (size, height, width, padding_x, gap, radius, text_size, icon_size) in cases {
            let metrics = metrics(size, &theme);
            assert_eq!(
                (
                    metrics.height,
                    metrics.width,
                    metrics.padding_x,
                    metrics.gap
                ),
                (px(height), width.map(px), px(padding_x), px(gap)),
                "{size:?}"
            );
            assert_eq!(
                (metrics.radius, metrics.text_size, metrics.icon_size),
                (radius, text_size, px(icon_size)),
                "{size:?}"
            );
        }
    }

    #[test]
    fn icon_side_has_less_padding() {
        let theme = Theme::light();
        let medium = metrics(ButtonSize::Medium, &theme);
        assert_eq!(padding(&medium, false, false), (px(10.), px(10.)));
        assert_eq!(padding(&medium, true, false), (px(8.), px(10.)));
        assert_eq!(padding(&medium, false, true), (px(10.), px(8.)));
        let extra_small = metrics(ButtonSize::ExtraSmall, &theme);
        assert_eq!(padding(&extra_small, true, false), (px(6.), px(8.)));
    }
}
