//! shadcn `<Collapsible>`.

use std::{panic::Location, rc::Rc};

use gpui::{AnyElement, App, ElementId, StyleRefinement, Window, div, prelude::*};

type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// The container of a collapsible section. A plain div: it holds no state. Keep `open` in your
/// view and pass it to its [`CollapsibleTrigger`] and its [`CollapsibleContent`].
#[derive(IntoElement, Default)]
pub struct Collapsible {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The clickable wrapper around the element that opens and closes the content. A click reports
/// the opposite of `open` to [`CollapsibleTrigger::on_open_change`]. The wrapper takes the
/// click: its child (a [`Button`](crate::Button) without `on_click`) must not handle clicks
/// itself. Its id defaults to the call site of [`CollapsibleTrigger::new`].
#[derive(IntoElement)]
pub struct CollapsibleTrigger {
    id: ElementId,
    open: bool,
    on_open_change: Option<OpenChangeHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The content shown while the collapsible is open. While closed it is hidden and takes no space.
#[derive(IntoElement, Default)]
pub struct CollapsibleContent {
    open: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Collapsible, CollapsibleTrigger, CollapsibleContent);
impl_parent_element!(Collapsible, CollapsibleTrigger, CollapsibleContent);

impl Default for CollapsibleTrigger {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Collapsible {
    /// Creates an empty collapsible.
    pub fn new() -> Self {
        Self::default()
    }
}

impl CollapsibleTrigger {
    /// Creates a trigger of a closed collapsible, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            open: false,
            on_open_change: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Tells the trigger whether the collapsible is open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the handler called on click with the new open state, the opposite of
    /// [`CollapsibleTrigger::open`]. Store the value and pass it to both parts.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl CollapsibleContent {
    /// Creates closed content.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows the content.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
}

impl RenderOnce for Collapsible {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div();
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for CollapsibleTrigger {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let open = self.open;
        let mut root = div().id(self.id).flex();
        root.style().refine(&self.style);
        root.when_some(self.on_open_change, |root, handler| {
            root.on_click(move |_, window, cx| handler(!open, window, cx))
        })
        .children(self.children)
    }
}

impl RenderOnce for CollapsibleContent {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div();
        root.style().refine(&self.style);
        if self.open {
            root.children(self.children)
        } else {
            root.hidden()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let root = Collapsible::new().child("Order");
        assert_eq!(root.children.len(), 1);

        let trigger = CollapsibleTrigger::new()
            .id("toggle")
            .open(true)
            .on_open_change(|_, _, _| {})
            .child("Toggle");
        assert_eq!(trigger.id, ElementId::Name("toggle".into()));
        assert!(trigger.open);
        assert!(trigger.on_open_change.is_some());
        assert_eq!(trigger.children.len(), 1);

        let content = CollapsibleContent::new().open(true).child("Content");
        assert!(content.open);
        assert_eq!(content.children.len(), 1);
    }

    #[test]
    fn defaults_are_closed() {
        assert!(!CollapsibleTrigger::new().open);
        assert!(CollapsibleTrigger::new().on_open_change.is_none());
        assert!(!CollapsibleContent::new().open);
    }
}
