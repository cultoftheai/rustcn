//! How the parts of a [`Questionnaire`](super::Questionnaire) find it: the root wraps each child in
//! a [`Scoped`] element that sets the current [`Scope`] while the child renders, and an item
//! wraps its children the same way to add its name.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Entity, Global, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, SharedString, Window,
};

use super::{QuestionnaireShortcuts, QuestionnaireState, SubmitHandler};

/// What a part needs from its questionnaire and its item.
#[derive(Clone)]
pub(crate) struct Scope {
    pub(crate) state: Entity<QuestionnaireState>,
    pub(crate) shortcuts: QuestionnaireShortcuts,
    pub(crate) on_submit: Option<Rc<SubmitHandler>>,
    pub(crate) item: Option<SharedString>,
}

impl Scope {
    /// The same scope inside the item `item`.
    pub(crate) fn with_item(&self, item: SharedString) -> Self {
        Self {
            item: Some(item),
            ..self.clone()
        }
    }
}

/// The scope of the part that is rendering.
#[derive(Default)]
struct CurrentScope(Option<Scope>);

impl Global for CurrentScope {}

/// The scope of the part that is rendering, or None outside a questionnaire.
pub(crate) fn current_scope(cx: &App) -> Option<Scope> {
    cx.try_global::<CurrentScope>()?.0.clone()
}

/// Wraps one child of a questionnaire or of an item. It adds no layout node:
/// `request_layout` saves the current scope, sets its own, lays the child out (which renders it),
/// then restores the saved scope.
pub(crate) struct Scoped {
    scope: Scope,
    child: AnyElement,
}

impl Scoped {
    pub(crate) fn new(scope: Scope, child: AnyElement) -> Self {
        Self { scope, child }
    }
}

impl IntoElement for Scoped {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Scoped {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let saved = current_scope(cx);
        cx.set_global(CurrentScope(Some(self.scope.clone())));
        let layout_id = self.child.request_layout(window, cx);
        cx.set_global(CurrentScope(saved));
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{Context, Render, RenderOnce, TestAppContext, div, prelude::*};

    use super::*;

    type Seen = Rc<RefCell<Vec<Option<SharedString>>>>;

    /// Records the item of the current scope when it renders.
    #[derive(IntoElement)]
    struct Probe(Seen);

    impl RenderOnce for Probe {
        fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
            let item = current_scope(cx).map(|scope| scope.item.unwrap_or_default());
            self.0.borrow_mut().push(item);
            div()
        }
    }

    struct View {
        scope: Scope,
        seen: Seen,
    }

    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let probe = || Probe(self.seen.clone()).into_any_element();
            let outer = self.scope.with_item("outer".into());
            let inner = self.scope.with_item("inner".into());
            let nested = div()
                .child(Scoped::new(inner, probe()))
                .child(probe())
                .into_any_element();
            div().child(Scoped::new(outer, nested)).child(probe())
        }
    }

    #[gpui::test]
    fn scope_is_restored_after_the_child(cx: &mut TestAppContext) {
        let state = cx.new(QuestionnaireState::new);
        let seen = Seen::default();
        let scope = Scope {
            state,
            shortcuts: QuestionnaireShortcuts::None,
            on_submit: None,
            item: None,
        };
        let log = seen.clone();
        let (_, cx) = cx.add_window_view(|_, _| View { scope, seen: log });
        cx.run_until_parked();
        assert_eq!(
            seen.borrow()[..3],
            [Some("inner".into()), Some("outer".into()), None]
        );
    }
}
