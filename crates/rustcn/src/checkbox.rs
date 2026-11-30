//! shadcn `<Checkbox>`.

use std::panic::Location;

use gpui::{AnyElement, App, Div, ElementId, Window, div, prelude::*, px};

use crate::theme::{ActiveTheme, Theme};

type ChangeHandler = Box<dyn Fn(bool, &mut Window, &mut App)>;

/// A controlled checkbox with an optional label given as children.
/// Its id defaults to the call site of [`Checkbox::new`].
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: bool,
    disabled: bool,
    on_change: Option<ChangeHandler>,
    children: Vec<AnyElement>,
}

impl_parent_element!(Checkbox);

impl Default for Checkbox {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Checkbox {
    /// Creates an unchecked checkbox identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            checked: false,
            disabled: false,
            on_change: None,
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets whether the box is checked.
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

impl RenderOnce for Checkbox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let checked = self.checked;
        let handler = self.on_change.filter(|_| !self.disabled);
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap_2()
            .text_size(cx.theme().text_sm)
            .child(check_box(checked, cx.theme()))
            .children(self.children)
            .when(self.disabled, |root| root.opacity(0.5))
            .when_some(handler, |root, handler| {
                root.cursor_pointer()
                    .on_click(move |_, window, cx| handler(!checked, window, cx))
            })
    }
}

fn check_box(checked: bool, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(16.))
        .rounded(theme.radius_sm)
        .border_1()
        .border_color(theme.primary)
        .text_size(theme.text_xs)
        .when(checked, |check| {
            check
                .bg(theme.primary)
                .text_color(theme.primary_foreground)
                .child("✓")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let checkbox = Checkbox::new()
            .id("terms")
            .checked(true)
            .disabled(true)
            .on_change(|_, _, _| {})
            .child("Accept");
        assert_eq!(checkbox.id, ElementId::Name("terms".into()));
        assert!(checkbox.checked);
        assert!(checkbox.disabled);
        assert!(checkbox.on_change.is_some());
        assert_eq!(checkbox.children.len(), 1);
    }
}
