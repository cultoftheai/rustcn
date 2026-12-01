//! shadcn `<ResizablePanelGroup>`, `<ResizablePanel>` and `<ResizableHandle>`: panels that the
//! user resizes by dragging the handles between them.

use std::panic::Location;

use gpui::{
    AlignSelf, AnyElement, App, Div, DragMoveEvent, ElementId, Empty, Entity, EntityId, Stateful,
    StyleRefinement, Window, div, prelude::*, px,
};

use crate::theme::{ActiveTheme, Theme};

mod layout;

use layout::{Layout, boundary, handle_target};

/// Direction of a [`ResizablePanelGroup`]: the axis along which its panels are laid out and
/// resized.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizableOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// A child of a [`ResizablePanelGroup`]: a panel or a handle.
pub enum ResizableChild {
    Panel(ResizablePanel),
    Handle(ResizableHandle),
}

impl From<ResizablePanel> for ResizableChild {
    fn from(panel: ResizablePanel) -> Self {
        Self::Panel(panel)
    }
}

impl From<ResizableHandle> for ResizableChild {
    fn from(handle: ResizableHandle) -> Self {
        Self::Handle(handle)
    }
}

/// A row or a column of panels that fills its parent. Dragging a handle between two panels
/// resizes them. The group keeps the sizes itself, keyed by its id, which defaults to the
/// call site of [`ResizablePanelGroup::new`].
#[derive(IntoElement)]
pub struct ResizablePanelGroup {
    id: ElementId,
    orientation: ResizableOrientation,
    style: StyleRefinement,
    children: Vec<ResizableChild>,
}

/// A panel of a [`ResizablePanelGroup`]. Its size is a share of the group.
#[derive(Default)]
pub struct ResizablePanel {
    default_size: Option<f32>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A 1px line between two panels of a [`ResizablePanelGroup`] that the user drags to resize
/// them.
#[derive(Default)]
pub struct ResizableHandle {
    with_handle: bool,
    style: StyleRefinement,
}

/// The value of an active drag of a handle: the layout entity of its group and the index of
/// the panel before the handle.
#[derive(Clone, Copy)]
struct ResizeDrag {
    layout: EntityId,
    before: usize,
}

impl_styled!(ResizablePanelGroup, ResizablePanel, ResizableHandle);
impl_parent_element!(ResizablePanel);

impl Default for ResizablePanelGroup {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl ResizablePanelGroup {
    /// Creates an empty horizontal group, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            orientation: ResizableOrientation::default(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id, which keys the sizes of the panels.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the axis along which the panels are laid out and resized.
    pub fn orientation(mut self, orientation: ResizableOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Adds a panel or a handle.
    pub fn child(mut self, child: impl Into<ResizableChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds panels or handles.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<ResizableChild>>,
    ) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl ResizablePanel {
    /// Creates a panel without default size: it gets an equal share of what the other panels
    /// leave.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the initial size in percent of the group: shadcn `defaultSize="50%"` is
    /// `default_size(50.)`.
    pub fn default_size(mut self, percent: f32) -> Self {
        self.default_size = Some(percent);
        self
    }
}

impl ResizableHandle {
    /// Creates a handle without grip.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows the visible grip in the middle of the line.
    pub fn with_handle(mut self, with_handle: bool) -> Self {
        self.with_handle = with_handle;
        self
    }
}

impl RenderOnce for ResizablePanelGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| Layout::default());
        let defaults = self.default_sizes();
        state.update(cx, |layout, _| layout.sync(&defaults));
        let sizes = state.read(cx).sizes.clone();
        let mut root = self.root(&state);
        root.style().refine(&self.style);
        let children = self.render_children(state.entity_id(), &sizes, cx.theme());
        root.children(children)
    }
}

impl ResizablePanelGroup {
    /// The default size of each panel, in the order of the panels.
    fn default_sizes(&self) -> Vec<Option<f32>> {
        self.children
            .iter()
            .filter_map(|child| match child {
                ResizableChild::Panel(panel) => Some(panel.default_size),
                ResizableChild::Handle(_) => None,
            })
            .collect()
    }

    /// The flex row or column that clips the panels and resizes them while a handle of this
    /// group is dragged.
    fn root(&self, state: &Entity<Layout>) -> Stateful<Div> {
        let state = state.clone();
        let orientation = self.orientation;
        div()
            .id(self.id.clone())
            .flex()
            .size_full()
            .overflow_hidden()
            .when(orientation == ResizableOrientation::Vertical, |root| {
                root.flex_col()
            })
            .on_drag_move::<ResizeDrag>(move |event, _, cx| {
                follow_drag(&state, orientation, event, cx)
            })
    }

    /// The panels at their sizes and the handles, each handle with the drag target of the
    /// panels around it.
    fn render_children(self, layout: EntityId, sizes: &[f32], theme: &Theme) -> Vec<AnyElement> {
        let mut panels_before = 0;
        let mut handles_before = 0;
        let mut elements = Vec::with_capacity(self.children.len());
        for child in self.children {
            let element = match child {
                ResizableChild::Panel(panel) => {
                    panels_before += 1;
                    panel.render(sizes[panels_before - 1])
                }
                ResizableChild::Handle(handle) => {
                    let id = ElementId::NamedChild(
                        Box::new(self.id.clone()),
                        format!("handle-{handles_before}").into(),
                    );
                    handles_before += 1;
                    let drag = handle_target(panels_before, sizes.len())
                        .map(|before| ResizeDrag { layout, before });
                    handle.render(self.orientation, id, drag, theme)
                }
            };
            elements.push(element.into_any_element());
        }
        elements
    }
}

impl ResizablePanel {
    /// The panel at `size` percent of the group: it shares the group length with the other
    /// panels in proportion to their sizes, and clips its children.
    fn render(self, size: f32) -> Div {
        let mut root = div()
            .relative()
            .flex_basis(px(0.))
            .flex_shrink()
            .overflow_hidden();
        root.style().flex_grow = Some(size);
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl ResizableHandle {
    /// The line with its grip, and its drag area when `drag` is set.
    fn render(
        self,
        orientation: ResizableOrientation,
        id: ElementId,
        drag: Option<ResizeDrag>,
        theme: &Theme,
    ) -> Div {
        let mut line = line(theme, orientation);
        line.style().refine(&self.style);
        line.when(self.with_handle, |line| {
            line.child(grip(theme, orientation))
        })
        .when_some(drag, |line, drag| {
            line.child(drag_area(id, orientation, drag))
        })
    }
}

/// Moves the boundary of the dragged handle to the pointer when the handle belongs to this
/// group.
fn follow_drag(
    state: &Entity<Layout>,
    orientation: ResizableOrientation,
    event: &DragMoveEvent<ResizeDrag>,
    cx: &mut App,
) {
    let drag = *event.drag(cx);
    if drag.layout != state.entity_id() {
        return;
    }
    let boundary = boundary(event.event.position, event.bounds, orientation);
    state.update(cx, |layout, cx| {
        if layout.move_boundary(drag.before, boundary) {
            cx.notify();
        }
    });
}

/// The 1px line in the border color across the group, centering its grip.
fn line(theme: &Theme, orientation: ResizableOrientation) -> Div {
    let line = div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .bg(theme.border);
    match orientation {
        ResizableOrientation::Horizontal => {
            let mut line = line.w(px(1.));
            line.style().align_self = Some(AlignSelf::Stretch);
            line
        }
        ResizableOrientation::Vertical => line.h(px(1.)).w_full(),
    }
}

/// The 4px wide area centered on the line that takes the pointer and starts a drag.
fn drag_area(id: ElementId, orientation: ResizableOrientation, drag: ResizeDrag) -> Stateful<Div> {
    let area = div().id(id).absolute();
    let area = match orientation {
        ResizableOrientation::Horizontal => area
            .top_0()
            .bottom_0()
            .left(px(-1.5))
            .w(px(4.))
            .cursor_ew_resize(),
        ResizableOrientation::Vertical => area
            .left_0()
            .right_0()
            .top(px(-1.5))
            .h(px(4.))
            .cursor_ns_resize(),
    };
    area.on_drag(drag, |_, _, _, cx| cx.new(|_| Empty))
}

/// The `.cn-resizable-handle-icon` pill: 4x24px along a vertical line, turned by 90 degrees
/// in a vertical group.
fn grip(theme: &Theme, orientation: ResizableOrientation) -> Div {
    let grip = div()
        .flex()
        .flex_none()
        .rounded(theme.radius_lg)
        .bg(theme.border);
    match orientation {
        ResizableOrientation::Horizontal => grip.w(px(4.)).h(px(24.)),
        ResizableOrientation::Vertical => grip.w(px(24.)).h(px(4.)),
    }
}

#[cfg(test)]
mod tests {
    use gpui::relative;

    use super::*;

    #[test]
    fn defaults() {
        let group = ResizablePanelGroup::new();
        assert_eq!(group.orientation, ResizableOrientation::Horizontal);
        assert!(group.children.is_empty());
        assert_eq!(
            ResizablePanelGroup::default().orientation,
            ResizableOrientation::Horizontal
        );
        assert_eq!(ResizablePanel::new().default_size, None);
        assert!(!ResizableHandle::new().with_handle);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = ResizablePanelGroup::new();
        let second = ResizablePanelGroup::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn setters_store_values() {
        let group = ResizablePanelGroup::new()
            .id("layout")
            .orientation(ResizableOrientation::Vertical)
            .child(ResizablePanel::new().default_size(25.).child("One"))
            .child(ResizableHandle::new().with_handle(true))
            .children([ResizablePanel::new()]);
        assert_eq!(group.id, ElementId::Name("layout".into()));
        assert_eq!(group.orientation, ResizableOrientation::Vertical);
        assert_eq!(group.children.len(), 3);
        let ResizableChild::Panel(panel) = &group.children[0] else {
            panic!("the first child is not a panel");
        };
        assert_eq!(panel.default_size, Some(25.));
        assert_eq!(panel.children.len(), 1);
        let ResizableChild::Handle(handle) = &group.children[1] else {
            panic!("the second child is not a handle");
        };
        assert!(handle.with_handle);
        assert!(matches!(group.children[2], ResizableChild::Panel(_)));
    }

    #[test]
    fn handle_line_is_1px_in_the_border_color() {
        for theme in [Theme::light(), Theme::dark()] {
            let mut horizontal = line(&theme, ResizableOrientation::Horizontal);
            assert_eq!(horizontal.style().background, Some(theme.border.into()));
            assert_eq!(horizontal.style().flex_shrink, Some(0.));
            assert_eq!(horizontal.style().size.width, Some(px(1.).into()));
            assert_eq!(horizontal.style().align_self, Some(AlignSelf::Stretch));
            let mut vertical = line(&theme, ResizableOrientation::Vertical);
            assert_eq!(vertical.style().background, Some(theme.border.into()));
            assert_eq!(vertical.style().flex_shrink, Some(0.));
            assert_eq!(vertical.style().size.height, Some(px(1.).into()));
            assert_eq!(vertical.style().size.width, Some(relative(1.).into()));
        }
    }

    #[test]
    fn grip_is_a_4_by_24_pill_turned_in_vertical_groups() {
        let cases = [
            (ResizableOrientation::Horizontal, px(4.), px(24.)),
            (ResizableOrientation::Vertical, px(24.), px(4.)),
        ];
        for theme in [Theme::light(), Theme::dark()] {
            for (orientation, width, height) in cases {
                let mut grip = grip(&theme, orientation);
                let style = grip.style();
                assert_eq!(style.size.width, Some(width.into()), "{orientation:?}");
                assert_eq!(style.size.height, Some(height.into()), "{orientation:?}");
                assert_eq!(style.background, Some(theme.border.into()));
                assert_eq!(
                    style.corner_radii.top_left,
                    Some(theme.radius_lg.into()),
                    "{orientation:?}"
                );
            }
        }
    }
}
