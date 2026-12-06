//! shadcn `<Checkbox>`.

use std::panic::Location;

use gpui::{
    App, Div, ElementId, FocusHandle, Hsla, Stateful, StyleRefinement, Window, div, prelude::*, px,
    transparent_black,
};

use crate::{
    components::native_select::invalid_ring,
    focus::{focus_handle, focus_ring, focusable, on_press, shows_ring},
    icon::{Icon, IconName},
    theme::{ActiveTheme, Theme, ThemeMode},
};

type ChangeHandler = Box<dyn Fn(bool, &mut Window, &mut App)>;

/// A 16px box that toggles between checked and not checked. It is controlled: the caller
/// stores [`Checkbox::checked`] and updates it in [`Checkbox::on_change`]. Its id defaults to
/// the call site of [`Checkbox::new`]; set [`Checkbox::id`] when creating checkboxes in a
/// loop.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    invalid: bool,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl_styled!(Checkbox);

impl Default for Checkbox {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Checkbox {
    /// Creates an unchecked, enabled and valid checkbox identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            checked: false,
            indeterminate: false,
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

    /// Shows the checkbox as checked: a `primary` box with a check icon.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Shows the check in the inherited text color on the unchecked background and
    /// border while [`Checkbox::checked`] is false. `checked` wins.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Disables the checkbox: half opacity, the not-allowed cursor and no click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the checkbox as invalid: a destructive border and ring.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Sets the handler called on click with the new checked state, the opposite of
    /// [`Checkbox::checked`].
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = colors(self.checked, self.invalid, cx.theme());
        let focus = (!self.disabled).then(|| focus_handle(&self.id, window, cx));
        let ring = focus
            .as_ref()
            .is_some_and(|handle| shows_ring(handle, window, cx));
        let base = base(self.id, &colors);
        let mut root = match focus {
            None => base.opacity(0.5).cursor_not_allowed(),
            Some(handle) => interactive(base, &handle, self.checked, self.on_change),
        };
        root.style().refine(&self.style);
        root.when_some(colors.ring, |root, ring| {
            root.child(invalid_ring(ring, px(4.)))
        })
        .when(ring, |root| root.child(focus_ring(px(4.), cx.theme())))
        .when(shows_check(self.checked, self.indeterminate), |root| {
            root.child(indicator(colors.indicator))
        })
    }
}

/// The colors of a checkbox.
#[derive(Clone, Copy, Debug, PartialEq)]
struct CheckboxColors {
    background: Hsla,
    border: Hsla,
    /// ring-3 of an invalid checkbox.
    ring: Option<Hsla>,
    /// The check icon color of a checked checkbox.
    indicator: Option<Hsla>,
}

/// The nova colors: an `input` border, `primary` when checked; a destructive border and ring
/// when invalid. In dark mode the destructive border of an invalid checkbox wins over the
/// primary border of a checked one.
fn colors(checked: bool, invalid: bool, theme: &Theme) -> CheckboxColors {
    let dark = theme.mode() == ThemeMode::Dark;
    let background = match (checked, dark) {
        (true, _) => theme.primary,
        (false, true) => theme.input.opacity(0.3),
        (false, false) => transparent_black(),
    };
    let border = match (invalid, checked, dark) {
        (true, _, true) => theme.destructive.opacity(0.5),
        (true, false, false) => theme.destructive,
        (_, true, _) => theme.primary,
        (false, false, _) => theme.input,
    };
    let ring = invalid.then(|| theme.destructive.opacity(if dark { 0.4 } else { 0.2 }));
    CheckboxColors {
        background,
        border,
        ring,
        indicator: checked.then_some(theme.primary_foreground),
    }
}

/// The 16px box with 4px corners that centers its indicator.
fn base(id: ElementId, colors: &CheckboxColors) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(px(16.))
        .rounded(px(4.))
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
}

/// Focusable, toggled by a click and by Space.
fn interactive(
    root: Stateful<Div>,
    handle: &FocusHandle,
    checked: bool,
    on_change: Option<ChangeHandler>,
) -> Stateful<Div> {
    focusable(root, handle).when_some(on_change, |root, handler| {
        on_press(root, false, move |window, cx| handler(!checked, window, cx))
    })
}

/// Whether the check icon shows: when checked, or when indeterminate.
fn shows_check(checked: bool, indeterminate: bool) -> bool {
    checked || indeterminate
}

/// The 14px check icon, in `color` or else in the inherited text color.
fn indicator(color: Option<Hsla>) -> Icon {
    let icon = Icon::new(IconName::Check).size(px(14.));
    match color {
        Some(color) => icon.text_color(color),
        None => icon,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let checkbox = Checkbox::new();
        assert!(!checkbox.checked);
        assert!(!checkbox.disabled);
        assert!(!checkbox.invalid);
        assert!(checkbox.on_change.is_none());
        assert!(!Checkbox::default().checked);
    }

    #[test]
    fn setters_store_values() {
        let checkbox = Checkbox::new()
            .id("terms")
            .checked(true)
            .disabled(true)
            .invalid(true)
            .on_change(|_, _, _| {});
        assert_eq!(checkbox.id, ElementId::Name("terms".into()));
        assert!(checkbox.checked);
        assert!(checkbox.disabled);
        assert!(checkbox.invalid);
        assert!(checkbox.on_change.is_some());
    }

    #[test]
    fn indeterminate_shows_the_check() {
        let cases = [
            (false, false, false),
            (false, true, true),
            (true, false, true),
            (true, true, true),
        ];
        for (checked, indeterminate, shows) in cases {
            assert_eq!(
                shows_check(checked, indeterminate),
                shows,
                "checked={checked} indeterminate={indeterminate}"
            );
        }
        assert!(Checkbox::new().indeterminate(true).indeterminate);
        assert!(!Checkbox::new().indeterminate);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = Checkbox::new();
        let second = Checkbox::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn colors_follow_checked_invalid_and_mode() {
        let light = Theme::light();
        let dark = Theme::dark();
        let none = transparent_black();
        let cases = [
            (&light, false, false, none, light.input, None, None),
            (
                &light,
                true,
                false,
                light.primary,
                light.primary,
                None,
                Some(light.primary_foreground),
            ),
            (
                &light,
                false,
                true,
                none,
                light.destructive,
                Some(light.destructive.opacity(0.2)),
                None,
            ),
            (
                &light,
                true,
                true,
                light.primary,
                light.primary,
                Some(light.destructive.opacity(0.2)),
                Some(light.primary_foreground),
            ),
            (
                &dark,
                false,
                false,
                dark.input.opacity(0.3),
                dark.input,
                None,
                None,
            ),
            (
                &dark,
                true,
                false,
                dark.primary,
                dark.primary,
                None,
                Some(dark.primary_foreground),
            ),
            (
                &dark,
                false,
                true,
                dark.input.opacity(0.3),
                dark.destructive.opacity(0.5),
                Some(dark.destructive.opacity(0.4)),
                None,
            ),
            (
                &dark,
                true,
                true,
                dark.primary,
                dark.destructive.opacity(0.5),
                Some(dark.destructive.opacity(0.4)),
                Some(dark.primary_foreground),
            ),
        ];
        for (theme, checked, invalid, background, border, ring, indicator) in cases {
            assert_eq!(
                colors(checked, invalid, theme),
                CheckboxColors {
                    background,
                    border,
                    ring,
                    indicator,
                },
                "{:?} checked={checked} invalid={invalid}",
                theme.mode()
            );
        }
    }
}
