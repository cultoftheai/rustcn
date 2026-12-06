//! How the parts of a [`SidebarProvider`](super::SidebarProvider) find its state: the provider
//! wraps the sidebar and each child in a [`Scoped`] element that sets the current [`Scope`]
//! while the child renders, like `useSidebar` in shadcn.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Global, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, Window,
};

use super::{SidebarCollapsible, SidebarSide, SidebarVariant};

/// The handler that receives the new open state of the sidebar.
pub(crate) type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// What a part needs from its provider and its sidebar.
#[derive(Clone)]
pub(crate) struct Scope {
    pub(crate) open: bool,
    pub(crate) side: SidebarSide,
    pub(crate) variant: SidebarVariant,
    pub(crate) collapsible: SidebarCollapsible,
    pub(crate) on_open_change: Option<OpenChangeHandler>,
    /// Whether the window is narrower than 768px, where the sidebar is a sheet.
    pub(crate) mobile: bool,
    /// Whether the sheet of the mobile sidebar is open.
    pub(crate) open_mobile: bool,
    pub(crate) on_open_mobile_change: Option<OpenChangeHandler>,
}

impl Scope {
    /// Whether the sidebar is collapsed to its icons (shadcn `group-data-[collapsible=icon]`).
    pub(crate) fn collapsed_to_icons(&self) -> bool {
        !self.mobile && !self.open && self.collapsible == SidebarCollapsible::Icon
    }

    /// Opens or closes the mobile sheet below 768px, and reports the opposite open state to
    /// the handler from 768px (shadcn `toggleSidebar`).
    pub(crate) fn toggle(&self, window: &mut Window, cx: &mut App) {
        if self.mobile {
            self.set_open_mobile(!self.open_mobile, window, cx);
        } else if let Some(handler) = &self.on_open_change {
            handler(!self.open, window, cx);
        }
    }

    /// Opens or closes the mobile sheet.
    pub(crate) fn set_open_mobile(&self, open: bool, window: &mut Window, cx: &mut App) {
        if let Some(handler) = &self.on_open_mobile_change {
            handler(open, window, cx);
        }
    }
}

/// The scope of the part that is rendering.
#[derive(Default)]
struct CurrentScope(Option<Scope>);

impl Global for CurrentScope {}

/// The scope of the part that is rendering, or None outside a provider.
pub(crate) fn current_scope(cx: &App) -> Option<Scope> {
    cx.try_global::<CurrentScope>()?.0.clone()
}

/// Wraps the sidebar or one child of a provider. It adds no layout node:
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

    type Seen = Rc<RefCell<Vec<Option<bool>>>>;

    /// Records the open state of the current scope when it renders.
    #[derive(IntoElement)]
    struct Probe(Seen);

    impl RenderOnce for Probe {
        fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
            self.0
                .borrow_mut()
                .push(current_scope(cx).map(|scope| scope.open));
            div()
        }
    }

    struct View {
        seen: Seen,
    }

    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let probe = || Probe(self.seen.clone()).into_any_element();
            div()
                .child(Scoped::new(scope(false, SidebarCollapsible::Icon), probe()))
                .child(probe())
        }
    }

    fn scope(open: bool, collapsible: SidebarCollapsible) -> Scope {
        Scope {
            open,
            side: SidebarSide::Left,
            variant: SidebarVariant::Sidebar,
            collapsible,
            on_open_change: None,
            mobile: false,
            open_mobile: false,
            on_open_mobile_change: None,
        }
    }

    /// A scope whose handlers log `("desktop" | "mobile", value)`.
    fn logging_scope(mobile: bool, log: &Rc<RefCell<Vec<(&'static str, bool)>>>) -> Scope {
        let (desktop, sheet) = (log.clone(), log.clone());
        Scope {
            mobile,
            open_mobile: false,
            on_open_change: Some(Rc::new(move |open, _, _| {
                desktop.borrow_mut().push(("desktop", open))
            })),
            on_open_mobile_change: Some(Rc::new(move |open, _, _| {
                sheet.borrow_mut().push(("mobile", open))
            })),
            ..scope(true, SidebarCollapsible::Offcanvas)
        }
    }

    #[gpui::test]
    fn toggle_opens_the_sheet_on_mobile_and_reports_the_open_state_on_desktop(
        cx: &mut TestAppContext,
    ) {
        let log = Rc::new(RefCell::new(Vec::new()));
        let cx = cx.add_empty_window();
        cx.update(|window, cx| {
            logging_scope(true, &log).toggle(window, cx);
            logging_scope(false, &log).toggle(window, cx);
        });
        assert_eq!(*log.borrow(), [("mobile", true), ("desktop", false)]);
    }

    #[test]
    fn mobile_sidebar_never_collapses_to_icons() {
        let scope = Scope {
            mobile: true,
            ..scope(false, SidebarCollapsible::Icon)
        };
        assert!(!scope.collapsed_to_icons());
    }

    #[gpui::test]
    fn scoped_sets_the_scope_while_the_child_renders_and_restores_it(cx: &mut TestAppContext) {
        let seen = Seen::default();
        let log = seen.clone();
        let (_, cx) = cx.add_window_view(|_, _| View { seen: log });
        cx.run_until_parked();
        assert_eq!(seen.borrow()[..2], [Some(false), None]);
    }

    #[test]
    fn collapsed_to_icons_only_in_icon_mode() {
        let cases = [
            (false, SidebarCollapsible::Icon, true),
            (true, SidebarCollapsible::Icon, false),
            (false, SidebarCollapsible::Offcanvas, false),
            (false, SidebarCollapsible::None, false),
        ];
        for (open, collapsible, expected) in cases {
            assert_eq!(
                scope(open, collapsible).collapsed_to_icons(),
                expected,
                "{open} {collapsible:?}"
            );
        }
    }
}
