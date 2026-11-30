//! shadcn `<Switch>`.

use std::panic::Location;

use gpui::{App, ElementId, Window, div, prelude::*, px};

use crate::theme::ActiveTheme;

type ChangeHandler = Box<dyn Fn(bool, &mut Window, &mut App)>;

/// A controlled on/off toggle. Its id defaults to the call site of [`Switch::new`].
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl Default for Switch {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Switch {
    /// Creates an off switch identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            checked: false,
            disabled: false,
            on_change: None,
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets whether the switch is on.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Disables toggling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the handler called with the toggled value on click.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let checked = self.checked;
        let handler = self.on_change.filter(|_| !self.disabled);
        let thumb = div()
            .size(px(20.))
            .rounded_full()
            .bg(theme.background)
            .shadow_sm();
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .w(px(44.))
            .h(px(24.))
            .p(px(2.))
            .rounded_full()
            .bg(if checked { theme.primary } else { theme.input })
            .when(checked, |track| track.justify_end())
            .when(self.disabled, |track| track.opacity(0.5))
            .child(thumb)
            .when_some(handler, |track, handler| {
                track
                    .cursor_pointer()
                    .on_click(move |_, window, cx| handler(!checked, window, cx))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let switch = Switch::new()
            .id("wifi")
            .checked(true)
            .disabled(true)
            .on_change(|_, _, _| {});
        assert_eq!(switch.id, ElementId::Name("wifi".into()));
        assert!(switch.checked);
        assert!(switch.disabled);
        assert!(switch.on_change.is_some());
    }
}
