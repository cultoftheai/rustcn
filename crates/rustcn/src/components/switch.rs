//! shadcn `<Switch>`.

use std::panic::Location;

use gpui::{
    App, Div, ElementId, FocusHandle, Hsla, Pixels, Stateful, StyleRefinement, Window, div,
    prelude::*, px, transparent_black,
};

use crate::{
    components::native_select::invalid_ring,
    focus::{focus_handle, focus_ring, focusable, on_press, shows_ring},
    theme::{ActiveTheme, Theme, ThemeMode},
};

/// Width, height and thumb size of a [`Switch`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchSize {
    Small,
    #[default]
    Default,
}

type ChangeHandler = Box<dyn Fn(bool, &mut Window, &mut App)>;

/// A control that toggles between checked and not checked. It is controlled: the caller
/// stores [`Switch::checked`] and updates it in [`Switch::on_change`]. Its id defaults to the
/// call site of [`Switch::new`]; set [`Switch::id`] when creating switches in a loop.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    size: SwitchSize,
    checked: bool,
    disabled: bool,
    invalid: bool,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl_styled!(Switch);

impl Default for Switch {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Switch {
    /// Creates a default, unchecked, enabled and valid switch identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            size: SwitchSize::default(),
            checked: false,
            disabled: false,
            invalid: false,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: SwitchSize) -> Self {
        self.size = size;
        self
    }

    /// Shows the switch as checked: a `primary` track with the thumb at the end.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Disables the switch: half opacity, the not-allowed cursor and no click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the switch as invalid: a destructive border and ring.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Sets the handler called on click with the new checked state, the opposite of
    /// [`Switch::checked`].
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = colors(self.checked, self.invalid, cx.theme());
        let metrics = metrics(self.size);
        let focus = (!self.disabled).then(|| focus_handle(&self.id, window, cx));
        let ring = focus
            .as_ref()
            .is_some_and(|handle| shows_ring(handle, window, cx));
        let base = base(self.id, &colors, &metrics);
        let mut root = match focus {
            None => base.opacity(0.5).cursor_not_allowed(),
            Some(handle) => interactive(base, &handle, self.checked, self.on_change),
        };
        root.style().refine(&self.style);
        root.child(thumb(
            &metrics,
            thumb_offset(self.size, self.checked),
            colors.thumb,
        ))
        .when_some(colors.ring, |root, ring| {
            root.child(invalid_ring(ring, metrics.height / 2.))
        })
        .when(ring, |root| {
            root.child(focus_ring(metrics.height / 2., cx.theme()))
        })
    }
}

/// Colors of a switch in a checked and invalid state.
#[derive(Debug, PartialEq)]
struct SwitchColors {
    track: Hsla,
    thumb: Hsla,
    border: Hsla,
    ring: Option<Hsla>,
}

/// The nova colors: an `input` track, `primary` when checked; a destructive border and ring
/// when invalid.
fn colors(checked: bool, invalid: bool, theme: &Theme) -> SwitchColors {
    let dark = theme.mode() == ThemeMode::Dark;
    let track = match (checked, dark) {
        (true, _) => theme.primary,
        (false, false) => theme.input,
        (false, true) => theme.input.opacity(0.8),
    };
    let thumb = match (checked, dark) {
        (_, false) => theme.background,
        (false, true) => theme.foreground,
        (true, true) => theme.primary_foreground,
    };
    let (border, ring) = match (invalid, dark) {
        (false, _) => (transparent_black(), None),
        (true, false) => (theme.destructive, Some(theme.destructive.opacity(0.2))),
        (true, true) => (
            theme.destructive.opacity(0.5),
            Some(theme.destructive.opacity(0.4)),
        ),
    };
    SwitchColors {
        track,
        thumb,
        border,
        ring,
    }
}

/// Dimensions of a switch size.
#[derive(Debug, PartialEq)]
struct SwitchMetrics {
    width: Pixels,
    height: Pixels,
    thumb: Pixels,
}

/// The nova dimensions of each size.
fn metrics(size: SwitchSize) -> SwitchMetrics {
    match size {
        SwitchSize::Small => SwitchMetrics {
            width: px(24.),
            height: px(14.),
            thumb: px(12.),
        },
        SwitchSize::Default => SwitchMetrics {
            width: px(32.),
            height: px(18.4),
            thumb: px(16.),
        },
    }
}

/// How far the thumb moves from the start: `translate-x-[calc(100%-2px)]` when checked.
fn thumb_offset(size: SwitchSize, checked: bool) -> Pixels {
    if checked {
        metrics(size).thumb - px(2.)
    } else {
        px(0.)
    }
}

fn base(id: ElementId, colors: &SwitchColors, metrics: &SwitchMetrics) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .flex_shrink_0()
        .items_center()
        .w(metrics.width)
        .h(metrics.height)
        .rounded_full()
        .border_1()
        .border_color(colors.border)
        .bg(colors.track)
}

/// Focusable, toggled by a click, Space and Enter.
fn interactive(
    root: Stateful<Div>,
    handle: &FocusHandle,
    checked: bool,
    on_change: Option<ChangeHandler>,
) -> Stateful<Div> {
    focusable(root, handle).when_some(on_change, |root, handler| {
        on_press(root, true, move |window, cx| handler(!checked, window, cx))
    })
}

/// The round thumb, moved `offset` from the start of the track.
fn thumb(metrics: &SwitchMetrics, offset: Pixels, color: Hsla) -> Div {
    div()
        .flex_shrink_0()
        .size(metrics.thumb)
        .ml(offset)
        .rounded_full()
        .bg(color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let switch = Switch::new();
        assert_eq!(switch.size, SwitchSize::Default);
        assert!(!switch.checked);
        assert!(!switch.disabled);
        assert!(!switch.invalid);
        assert!(switch.on_change.is_none());
        assert!(!Switch::default().checked);
    }

    #[test]
    fn setters_store_values() {
        let switch = Switch::new()
            .id("airplane-mode")
            .size(SwitchSize::Small)
            .checked(true)
            .disabled(true)
            .invalid(true)
            .on_change(|_, _, _| {});
        assert_eq!(switch.id, ElementId::Name("airplane-mode".into()));
        assert_eq!(switch.size, SwitchSize::Small);
        assert!(switch.checked);
        assert!(switch.disabled);
        assert!(switch.invalid);
        assert!(switch.on_change.is_some());
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = Switch::new();
        let second = Switch::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn colors_follow_checked_invalid_and_mode() {
        let light = Theme::light();
        let dark = Theme::dark();
        let none = transparent_black();
        let cases = [
            (
                &light,
                false,
                false,
                light.input,
                light.background,
                none,
                None,
            ),
            (
                &light,
                true,
                false,
                light.primary,
                light.background,
                none,
                None,
            ),
            (
                &light,
                false,
                true,
                light.input,
                light.background,
                light.destructive,
                Some(light.destructive.opacity(0.2)),
            ),
            (
                &dark,
                false,
                false,
                dark.input.opacity(0.8),
                dark.foreground,
                none,
                None,
            ),
            (
                &dark,
                true,
                false,
                dark.primary,
                dark.primary_foreground,
                none,
                None,
            ),
            (
                &dark,
                true,
                true,
                dark.primary,
                dark.primary_foreground,
                dark.destructive.opacity(0.5),
                Some(dark.destructive.opacity(0.4)),
            ),
        ];
        for (theme, checked, invalid, track, thumb, border, ring) in cases {
            assert_eq!(
                colors(checked, invalid, theme),
                SwitchColors {
                    track,
                    thumb,
                    border,
                    ring,
                },
                "{:?} checked={checked} invalid={invalid}",
                theme.mode()
            );
        }
    }

    #[test]
    fn checked_thumb_moves_to_the_end() {
        let cases = [
            (SwitchSize::Default, false, 0.),
            (SwitchSize::Default, true, 14.),
            (SwitchSize::Small, false, 0.),
            (SwitchSize::Small, true, 10.),
        ];
        for (size, checked, offset) in cases {
            assert_eq!(
                thumb_offset(size, checked),
                px(offset),
                "{size:?} checked={checked}"
            );
        }
    }

    #[test]
    fn size_metrics_follow_nova() {
        let cases = [
            (SwitchSize::Small, 24., 14., 12.),
            (SwitchSize::Default, 32., 18.4, 16.),
        ];
        for (size, width, height, thumb) in cases {
            assert_eq!(
                metrics(size),
                SwitchMetrics {
                    width: px(width),
                    height: px(height),
                    thumb: px(thumb),
                },
                "{size:?}"
            );
        }
    }
}
