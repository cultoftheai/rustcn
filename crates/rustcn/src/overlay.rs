//! Popups drawn above the page, also inside another popup.
//!
//! GPUI 0.2 draws a [`gpui::deferred`] element after the rest of the window, but panics when a
//! deferred element is drawn inside another one ("cannot call defer_draw during deferred
//! drawing"), for example a `Select` inside a `Popover` or a `Dialog`. [`top_layer`] replaces
//! `deferred`: the outermost overlay is deferred, and each overlay inside it is laid out and
//! drawn by the outermost one, after its own content and so above it.

use std::cell::{Cell, RefCell};

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Point, Position, Size, Style, Window,
};

thread_local! {
    /// How many overlays are laying out their content right now.
    static DEPTH: Cell<usize> = const { Cell::new(0) };
    /// For each outermost overlay drawing its content, the inner overlays found so far.
    static NESTED: RefCell<Vec<Vec<Nested>>> = const { RefCell::new(Vec::new()) };
}

/// Draws `child` above the rest of the window, like [`gpui::deferred`], also inside another
/// overlay.
pub(crate) fn top_layer(child: impl IntoElement) -> Overlay {
    Overlay {
        child: Some(child.into_any_element()),
        priority: 0,
        nested: false,
    }
}

/// An element whose child is drawn above the rest of the window. See [`top_layer`].
pub(crate) struct Overlay {
    child: Option<AnyElement>,
    priority: usize,
    nested: bool,
}

impl Overlay {
    /// Sets the drawing order among overlays: a higher priority is drawn on top.
    pub(crate) fn with_priority(mut self, priority: usize) -> Self {
        self.priority = priority;
        self
    }
}

/// An inner overlay that waits for the outermost one to lay it out and draw it.
struct Nested {
    child: AnyElement,
    origin: Point<Pixels>,
    priority: usize,
}

/// The content of an outermost overlay, followed by the inner overlays it draws.
struct Layer {
    content: AnyElement,
}

impl IntoElement for Overlay {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Overlay {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.nested = DEPTH.get() > 0;
        if self.nested {
            return (window.request_layout(placeholder(), [], cx), ());
        }
        let mut layer = self
            .child
            .take()
            .map(|content| Layer { content }.into_any_element());
        let layout_id = laying_out(|| layer.as_mut().map(|layer| layer.request_layout(window, cx)));
        self.child = layer;
        let layout_id = layout_id.unwrap_or_else(|| window.request_layout(placeholder(), [], cx));
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        let Some(child) = self.child.take() else {
            return;
        };
        if self.nested {
            let nested = Nested {
                child,
                origin: bounds.origin,
                priority: self.priority,
            };
            NESTED.with_borrow_mut(|stack| stack.last_mut().map(|found| found.push(nested)));
        } else {
            window.defer_draw(child, window.element_offset(), self.priority);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

impl IntoElement for Layer {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Layer {
    type RequestLayoutState = ();
    type PrepaintState = Vec<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.content.request_layout(window, cx), ())
    }

    /// Prepaints the content, then each inner overlay it holds, round by round in the order of
    /// their priorities, so an inner overlay is above the content and its own inner overlays
    /// are above it.
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        NESTED.with_borrow_mut(|stack| stack.push(Vec::new()));
        self.content.prepaint(window, cx);
        let mut drawn = Vec::new();
        while let Some(round) = take_round() {
            for nested in round {
                drawn.push(prepaint_nested(nested, window, cx));
            }
        }
        NESTED.with_borrow_mut(|stack| stack.pop());
        drawn
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        drawn: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.content.paint(window, cx);
        for element in drawn {
            element.paint(window, cx);
        }
    }
}

/// An empty box placed like the `anchored` element an overlay usually holds.
fn placeholder() -> Style {
    Style {
        position: Position::Absolute,
        ..Style::default()
    }
}

/// Runs `f` while the inner overlays it lays out know that they are nested.
fn laying_out<R>(f: impl FnOnce() -> R) -> R {
    DEPTH.set(DEPTH.get() + 1);
    let result = f();
    DEPTH.set(DEPTH.get() - 1);
    result
}

/// The inner overlays found since the last round, by priority, or `None` when there are none.
fn take_round() -> Option<Vec<Nested>> {
    let mut round = NESTED.with_borrow_mut(|stack| stack.last_mut().map(std::mem::take))?;
    round.sort_by_key(|nested| nested.priority);
    (!round.is_empty()).then_some(round)
}

/// Lays out an inner overlay in the window and prepaints it where it was placed.
fn prepaint_nested(mut nested: Nested, window: &mut Window, cx: &mut App) -> AnyElement {
    let viewport = window.viewport_size();
    let space = Size {
        width: AvailableSpace::Definite(viewport.width),
        height: AvailableSpace::Definite(viewport.height),
    };
    laying_out(|| {
        nested
            .child
            .prepaint_as_root(nested.origin, space, window, cx)
    });
    nested.child
}
