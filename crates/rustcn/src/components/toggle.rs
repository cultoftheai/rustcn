//! shadcn `<Toggle>`.

use std::panic::Location;

use gpui::{
    AnyElement, App, Div, ElementId, FocusHandle, FontWeight, Hsla, Pixels, Stateful,
    StyleRefinement, Window, div, prelude::*, px, transparent_black,
};

use crate::{
    focus::{focus_handle, focus_ring, focusable, on_press, shows_ring},
    icon::Icon,
    theme::{ActiveTheme, Theme},
};

/// Visual style of a [`Toggle`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}

/// Height, radius and text size of a [`Toggle`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleSize {
    Small,
    #[default]
    Default,
    Large,
}

type ChangeHandler = Box<dyn Fn(bool, &mut Window, &mut App)>;

/// A two-state button. It is controlled: the caller stores [`Toggle::pressed`] and updates it
/// in [`Toggle::on_change`]. Its id defaults to the call site of [`Toggle::new`]; set
/// [`Toggle::id`] when creating toggles in a loop.
#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    variant: ToggleVariant,
    size: ToggleSize,
    pressed: bool,
    disabled: bool,
    icon: Option<Icon>,
    on_change: Option<ChangeHandler>,
    focus_handle: Option<FocusHandle>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Toggle);
impl_parent_element!(Toggle);

impl Default for Toggle {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Toggle {
    /// Creates a default, not pressed toggle identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            variant: ToggleVariant::default(),
            size: ToggleSize::default(),
            pressed: false,
            disabled: false,
            icon: None,
            on_change: None,
            focus_handle: None,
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
    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: ToggleSize) -> Self {
        self.size = size;
        self
    }

    /// Shows the toggle as pressed.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    /// Disables the toggle: half opacity, no hover and no click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows an icon before the label, sized by the toggle size. Takes an [`IconName`](crate::IconName) or an
    /// [`Icon`], for example a filled one.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets the handler called on click with the new pressed state, the opposite of
    /// [`Toggle::pressed`].
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }

    /// Takes the focus handle from a [`ToggleGroup`](crate::ToggleGroup), which moves the
    /// focus between its items, instead of keeping one in the element state.
    pub(crate) fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }
}

impl RenderOnce for Toggle {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = self.focus(window, cx);
        let ring = focus
            .as_ref()
            .is_some_and(|handle| shows_ring(handle, window, cx));
        let theme = cx.theme();
        let colors = colors(self.variant, self.pressed, theme);
        let metrics = metrics(self.size, theme);
        let base = sized(base(self.id, &colors, theme), &metrics);
        let mut root = match focus {
            None => base.opacity(0.5).cursor_default(),
            Some(handle) => interactive(base, &handle, &colors, self.pressed, self.on_change),
        };
        root.style().refine(&self.style);
        root.children(self.icon.map(|icon| icon.size(metrics.icon_size)))
            .children(self.children)
            .when(ring, |root| root.child(focus_ring(metrics.radius, theme)))
    }
}

impl Toggle {
    /// The focus handle of an enabled toggle: the one of its group, or its own.
    fn focus(&mut self, window: &mut Window, cx: &mut App) -> Option<FocusHandle> {
        if self.disabled {
            return None;
        }
        let handle = self.focus_handle.take();
        Some(handle.unwrap_or_else(|| focus_handle(&self.id, window, cx)))
    }
}

/// Colors of a toggle variant in a pressed state.
#[derive(Debug, PartialEq)]
struct ToggleColors {
    background: Hsla,
    hover_background: Hsla,
    border: Option<Hsla>,
}

/// The nova colors: transparent, `muted` when pressed or hovered, an `input` border in outline.
fn colors(variant: ToggleVariant, pressed: bool, theme: &Theme) -> ToggleColors {
    let background = if pressed {
        theme.muted
    } else {
        transparent_black()
    };
    let border = match variant {
        ToggleVariant::Default => None,
        ToggleVariant::Outline => Some(theme.input),
    };
    ToggleColors {
        background,
        hover_background: theme.muted,
        border,
    }
}

/// Dimensions of a toggle size.
#[derive(Debug, PartialEq)]
struct ToggleMetrics {
    height: Pixels,
    radius: Pixels,
    text_size: Pixels,
    icon_size: Pixels,
}

/// The nova dimensions of each size.
fn metrics(size: ToggleSize, theme: &Theme) -> ToggleMetrics {
    let regular = |height: f32| ToggleMetrics {
        height: px(height),
        radius: theme.radius_lg,
        text_size: theme.text_sm,
        icon_size: px(16.),
    };
    match size {
        ToggleSize::Small => ToggleMetrics {
            height: px(28.),
            radius: theme.radius_md.min(px(12.)),
            text_size: px(12.8),
            icon_size: px(14.),
        },
        ToggleSize::Default => regular(32.),
        ToggleSize::Large => regular(36.),
    }
}

fn base(id: ElementId, colors: &ToggleColors, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .whitespace_nowrap()
        .gap_1()
        .px_2p5()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.foreground)
        .bg(colors.background)
        .when_some(colors.border, |toggle, border| {
            toggle.border_1().border_color(border)
        })
}

fn sized(toggle: Stateful<Div>, metrics: &ToggleMetrics) -> Stateful<Div> {
    toggle
        .h(metrics.height)
        .min_w(metrics.height)
        .rounded(metrics.radius)
        .text_size(metrics.text_size)
}

/// Focusable with a hover background, toggled by a click, Space and Enter.
fn interactive(
    toggle: Stateful<Div>,
    handle: &FocusHandle,
    colors: &ToggleColors,
    pressed: bool,
    on_change: Option<ChangeHandler>,
) -> Stateful<Div> {
    let hover_background = colors.hover_background;
    focusable(toggle, handle)
        .hover(move |style| style.bg(hover_background))
        .when_some(on_change, |toggle, handler| {
            on_press(toggle, true, move |window, cx| {
                handler(!pressed, window, cx)
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icon::IconName;

    #[test]
    fn setters_store_values() {
        let toggle = Toggle::new()
            .id("italic")
            .variant(ToggleVariant::Outline)
            .size(ToggleSize::Large)
            .pressed(true)
            .disabled(true)
            .icon(IconName::Italic)
            .on_change(|_, _, _| {});
        assert_eq!(toggle.id, ElementId::Name("italic".into()));
        assert_eq!(toggle.variant, ToggleVariant::Outline);
        assert_eq!(toggle.size, ToggleSize::Large);
        assert!(toggle.pressed);
        assert!(toggle.disabled);
        assert_eq!(
            toggle.icon.map(|icon| icon.path()),
            Some(IconName::Italic.path())
        );
        assert!(toggle.on_change.is_some());
    }

    #[test]
    fn icon_accepts_a_filled_icon() {
        let toggle = Toggle::new().icon(Icon::new(IconName::Bookmark).filled(true));
        assert_eq!(
            toggle.icon.map(|icon| icon.path()),
            Some(IconName::Bookmark.filled_path())
        );
    }

    #[test]
    fn defaults() {
        let toggle = Toggle::new().child("Italic");
        assert_eq!(toggle.variant, ToggleVariant::Default);
        assert_eq!(toggle.size, ToggleSize::Default);
        assert!(!toggle.pressed);
        assert!(!toggle.disabled);
        assert!(toggle.icon.is_none());
        assert!(toggle.on_change.is_none());
        assert_eq!(toggle.children.len(), 1);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = Toggle::new();
        let second = Toggle::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn variant_colors_use_theme_tokens() {
        let theme = Theme::light();
        let none = transparent_black();
        let cases = [
            (ToggleVariant::Default, false, none, None),
            (ToggleVariant::Default, true, theme.muted, None),
            (ToggleVariant::Outline, false, none, Some(theme.input)),
            (ToggleVariant::Outline, true, theme.muted, Some(theme.input)),
        ];
        for (variant, pressed, background, border) in cases {
            assert_eq!(
                colors(variant, pressed, &theme),
                ToggleColors {
                    background,
                    hover_background: theme.muted,
                    border,
                },
                "{variant:?} pressed={pressed}"
            );
        }
    }

    #[test]
    fn size_metrics_follow_nova() {
        let theme = Theme::light();
        let cases = [
            (ToggleSize::Small, 28., theme.radius_md, px(12.8), 14.),
            (
                ToggleSize::Default,
                32.,
                theme.radius_lg,
                theme.text_sm,
                16.,
            ),
            (ToggleSize::Large, 36., theme.radius_lg, theme.text_sm, 16.),
        ];
        for (size, height, radius, text_size, icon_size) in cases {
            assert_eq!(
                metrics(size, &theme),
                ToggleMetrics {
                    height: px(height),
                    radius,
                    text_size,
                    icon_size: px(icon_size),
                },
                "{size:?}"
            );
        }
    }
}
