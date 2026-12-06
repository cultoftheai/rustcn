//! shadcn `<Label>`.

use std::panic::Location;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, Stateful, StyleRefinement, Window,
    div, prelude::*, relative,
};

use crate::{
    components::field::refine_style,
    theme::{ActiveTheme, Theme},
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Text that names a control. A click calls `on_click`, which the caller uses to activate the
/// control. Its id defaults to the call site of [`Label::new`].
#[derive(IntoElement)]
pub struct Label {
    id: ElementId,
    disabled: bool,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Label);
impl_parent_element!(Label);

impl Default for Label {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Label {
    /// Creates an enabled label without a click handler, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            disabled: false,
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

    /// Shows the label of a disabled control: half transparent, the not-allowed cursor and no
    /// click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the click handler, used to activate the control the label names, like `htmlFor`.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Label {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let base = base(self.id, cx.theme());
        let mut root = if self.disabled {
            disabled(base)
        } else {
            base.when_some(self.on_click, |root, handler| root.on_click(handler))
        };
        refine_style(&mut root, &self.style);
        root.children(self.children)
    }
}

/// A row of children 8px apart, in 14px medium text whose line is as high as the font.
pub(crate) fn base(id: ElementId, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .text_size(theme.text_sm)
        .line_height(relative(1.))
        .font_weight(FontWeight::MEDIUM)
}

/// The look of a disabled label: half transparent with the not-allowed cursor.
fn disabled(root: Stateful<Div>) -> Stateful<Div> {
    root.opacity(0.5).cursor_not_allowed()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let label = Label::new().child("Email");
        assert!(!label.disabled);
        assert!(label.on_click.is_none());
        assert_eq!(label.children.len(), 1);
        assert!(!Label::default().disabled);
        assert_ne!(Label::new().id, Label::new().id);
    }

    #[test]
    fn setters_store_values() {
        let label = Label::new()
            .id("terms")
            .disabled(true)
            .on_click(|_, _, _| {});
        assert_eq!(label.id, ElementId::Name("terms".into()));
        assert!(label.disabled);
        assert!(label.on_click.is_some());
    }

    #[test]
    fn disabled_label_is_half_transparent() {
        let mut root = disabled(div().id("label"));
        assert_eq!(root.style().opacity, Some(0.5));
    }
}
