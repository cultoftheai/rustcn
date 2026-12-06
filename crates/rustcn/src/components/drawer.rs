//! shadcn `<Drawer>`: a panel that slides in from an edge of the window and is swiped back
//! toward it to close.

mod slide;
mod swipe;

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Div, ElementId, Empty, FocusHandle, FontWeight, MouseButton, Pixels, Size,
    Stateful, StyleRefinement, Window, anchored, black, div, point, prelude::*, px,
};

use crate::components::alert_dialog::lifecycle::{
    DialogState, Phase, fade, sync_phase, tab_bindings, trap_focus,
};
use crate::overlay::top_layer;
use crate::theme::{ActiveTheme, Theme};

use swipe::Swipe;

gpui::actions!(drawer, [Close]);

const KEY_CONTEXT: &str = "Drawer";

/// How far a vertical panel stays from the opposite edge of the window
/// (`max-h-[calc(100dvh-6rem)]`).
const TOP_GAP: Pixels = px(96.);

/// Binds the Escape key that closes an open [`Drawer`], and Tab and Shift-Tab inside it.
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([gpui::KeyBinding::new("escape", Close, Some(KEY_CONTEXT))]);
    cx.bind_keys(tab_bindings(KEY_CONTEXT));
}

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// The edge the drawer is attached to, and the direction a swipe dismisses it.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawerSwipeDirection {
    Up,
    Right,
    #[default]
    Down,
    Left,
}

/// A resting height of a vertical drawer, measured from the edge it is attached to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawerSnapPoint {
    /// A fraction of the window height, from 0.0 to 1.0.
    Fraction(f32),
    /// A height in pixels.
    Height(Pixels),
}

/// A panel along an edge of the window. It is controlled: keep `open` in your view and set it
/// to false in `on_close`. It slides its panel in from the edge, and Escape, a press outside
/// the panel and a swipe toward the edge call `on_close`.
///
/// Render drawers that open from each other next to each other, not inside each other: the
/// later one is drawn on top. A `Drawer` must not be a child of another overlay, and its
/// content must not hold one (`Popover`, `Select`, `NativeSelect`, `Tooltip`, `Dialog`,
/// ...): GPUI cannot draw a deferred element inside another one.
#[derive(IntoElement)]
pub struct Drawer {
    id: ElementId,
    open: bool,
    direction: DrawerSwipeDirection,
    show_swipe_handle: bool,
    modal: bool,
    disable_pointer_dismissal: bool,
    snap_points: Vec<DrawerSnapPoint>,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    footer: Option<DrawerFooter>,
    on_close: Option<CloseHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Drawer);
impl_parent_element!(Drawer);

impl Default for Drawer {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Drawer {
    /// Creates a closed, modal drawer at the bottom of the window without a swipe handle,
    /// identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            open: false,
            direction: DrawerSwipeDirection::default(),
            show_swipe_handle: false,
            modal: true,
            disable_pointer_dismissal: false,
            snap_points: Vec::new(),
            title: None,
            description: None,
            footer: None,
            on_close: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id, which keys the drawer state, its slide and its swipe.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Shows or hides the drawer.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the edge the drawer is attached to, which is also the direction a swipe closes it.
    pub fn swipe_direction(mut self, direction: DrawerSwipeDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Shows or hides the swipe handle on the inner edge of the panel.
    pub fn show_swipe_handle(mut self, show_swipe_handle: bool) -> Self {
        self.show_swipe_handle = show_swipe_handle;
        self
    }

    /// A modal drawer covers the page with an overlay that blocks it. A non-modal drawer has no
    /// overlay, and the page keeps its clicks.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Keeps the drawer open on a press outside the panel. Escape and a swipe still close it.
    pub fn disable_pointer_dismissal(mut self, disable: bool) -> Self {
        self.disable_pointer_dismissal = disable;
        self
    }

    /// Sets the heights a vertical drawer rests at. It opens at the first one. Left and right
    /// drawers ignore them.
    pub fn snap_points(mut self, points: impl IntoIterator<Item = DrawerSnapPoint>) -> Self {
        self.snap_points = points.into_iter().collect();
        self
    }

    /// Sets the title.
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// Sets the description shown below the title.
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    /// Sets the footer, pushed to the bottom of the panel.
    pub fn footer(mut self, footer: DrawerFooter) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Sets the handler called by Escape, a press outside the panel and a swipe toward the edge.
    /// Set `open` to false in it.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| DialogState::new(cx));
        let phase = sync_phase(&state, self.open, window, cx);
        if phase == Phase::Closed {
            return Empty.into_any_element();
        }
        let viewport = window.viewport_size();
        let progress = slide::sync(&self.id, phase, window, cx);
        let swipe = Swipe::sync(
            &self.id,
            phase,
            self.direction,
            self.active_snap_points(),
            viewport,
            window,
            cx,
        );
        let interactive = phase == Phase::Open;
        let handle = state.read(cx).handle.clone();
        let offset = slide::offset(progress, swipe.extent()).max(swipe.offset());
        let id = self.id.clone();
        let layer = swipe.measure(self.layer(viewport, interactive, swipe.overlay_opacity()));
        let panel = self.panel(swipe, interactive, &handle, viewport, offset, cx.theme());
        top_layer(anchored().position(point(px(0.), px(0.))).child(fade(
            &id,
            layer.child(panel),
            phase,
        )))
        .with_priority(1)
        .into_any_element()
    }
}

impl Drawer {
    /// The snap points that apply: those of a vertical drawer.
    fn active_snap_points(&self) -> &[DrawerSnapPoint] {
        if is_vertical(self.direction) {
            &self.snap_points
        } else {
            &[]
        }
    }

    /// The handler of a press outside the panel, unless pointer dismissal is disabled.
    fn pointer_dismissal(&self, interactive: bool) -> Option<CloseHandler> {
        self.on_close
            .clone()
            .filter(|_| interactive && !self.disable_pointer_dismissal)
    }

    /// The layer over the whole window. A modal drawer makes it a 10% black overlay, faded with
    /// the swipe, that blocks the page while the drawer is open.
    fn layer(&self, viewport: Size<Pixels>, interactive: bool, opacity: f32) -> Div {
        let layer = div().relative().w(viewport.width).h(viewport.height);
        if !self.modal {
            return layer;
        }
        layer
            .bg(black().opacity(0.1 * opacity))
            .when(interactive, |layer| layer.occlude())
            .when_some(self.pointer_dismissal(interactive), |layer, handler| {
                layer.on_mouse_down(MouseButton::Left, move |_, window, cx| handler(window, cx))
            })
    }

    fn panel(
        self,
        swipe: Swipe,
        interactive: bool,
        handle: &FocusHandle,
        viewport: Size<Pixels>,
        offset: Pixels,
        theme: &Theme,
    ) -> Stateful<Div> {
        let outside = self.pointer_dismissal(interactive).filter(|_| !self.modal);
        let sized = !self.active_snap_points().is_empty();
        let Self {
            id,
            direction,
            show_swipe_handle,
            title,
            description,
            footer,
            on_close,
            style,
            children,
            ..
        } = self;
        let on_close = on_close.filter(|_| interactive);
        let mut panel = placed(base(theme), direction, viewport, offset, theme)
            .when(sized, |panel| panel.h(viewport.height - TOP_GAP))
            .id(ElementId::NamedChild(Box::new(id.clone()), "panel".into()))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .when(interactive, |panel| {
                trap_focus(panel.occlude().key_context(KEY_CONTEXT), handle)
            })
            .when_some(on_close.clone(), |panel, handler| {
                panel.on_action(move |_: &Close, window, cx| handler(window, cx))
            })
            .when_some(outside, |panel, handler| {
                panel.on_mouse_down_out(move |_, window, cx| handler(window, cx))
            })
            .when(interactive, |panel| swipe.draggable(panel, on_close));
        panel.style().refine(&style);
        let content = content(
            header(title, description, direction, theme),
            children,
            footer,
        );
        let swipe_handle = show_swipe_handle.then(|| swipe_handle(&id, direction, theme));
        if handle_is_last(direction) {
            panel.child(content).children(swipe_handle)
        } else {
            panel.children(swipe_handle).child(content)
        }
    }
}

/// The panel styles that do not depend on the direction.
fn base(theme: &Theme) -> Div {
    div()
        .absolute()
        .flex()
        .bg(theme.popover)
        .text_color(theme.popover_foreground)
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .border_color(theme.border)
}

/// Puts the panel along the edge of `direction`, `offset` away from it, with a border and two
/// rounded corners on its inner edge.
fn placed(
    panel: Div,
    direction: DrawerSwipeDirection,
    viewport: Size<Pixels>,
    offset: Pixels,
    theme: &Theme,
) -> Div {
    match direction {
        DrawerSwipeDirection::Down => panel
            .flex_col()
            .left_0()
            .bottom(-offset)
            .w(viewport.width)
            .max_h(viewport.height - TOP_GAP)
            .rounded_t(theme.radius_xl)
            .border_t_1(),
        DrawerSwipeDirection::Up => panel
            .flex_col()
            .left_0()
            .top(-offset)
            .w(viewport.width)
            .max_h(viewport.height - TOP_GAP)
            .rounded_b(theme.radius_xl)
            .border_b_1(),
        DrawerSwipeDirection::Right => panel
            .flex_row()
            .top_0()
            .right(-offset)
            .h(viewport.height)
            .w(side_width(viewport.width))
            .rounded_l(theme.radius_xl)
            .border_l_1(),
        DrawerSwipeDirection::Left => panel
            .flex_row()
            .top_0()
            .left(-offset)
            .h(viewport.height)
            .w(side_width(viewport.width))
            .rounded_r(theme.radius_xl)
            .border_r_1(),
    }
}

fn is_vertical(direction: DrawerSwipeDirection) -> bool {
    matches!(
        direction,
        DrawerSwipeDirection::Up | DrawerSwipeDirection::Down
    )
}

/// The width of a left or right panel: 384px from a 640px viewport, else 3/4 of it.
fn side_width(viewport_width: Pixels) -> Pixels {
    if viewport_width >= px(640.) {
        px(384.)
    } else {
        viewport_width * 0.75
    }
}

/// The header of an up or down drawer centers its text.
fn header_is_centered(direction: DrawerSwipeDirection) -> bool {
    is_vertical(direction)
}

/// The swipe handle comes after the content on up and left drawers, before it on the others.
fn handle_is_last(direction: DrawerSwipeDirection) -> bool {
    matches!(
        direction,
        DrawerSwipeDirection::Up | DrawerSwipeDirection::Left
    )
}

/// The column that holds the header, the children and the footer, and clips what does not fit.
fn content(header: Option<Div>, children: Vec<AnyElement>, footer: Option<DrawerFooter>) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .overflow_hidden()
        .children(header)
        .children(children)
        .children(footer)
}

fn header(
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    direction: DrawerSwipeDirection,
    theme: &Theme,
) -> Option<Div> {
    if title.is_none() && description.is_none() {
        return None;
    }
    Some(
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .gap_0p5()
            .p_4()
            .pb_0()
            .when(header_is_centered(direction), |header| header.text_center())
            .children(title.map(|title| {
                div()
                    .text_color(theme.foreground)
                    .text_size(theme.text_base)
                    .line_height(px(24.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(title)
            }))
            .children(description.map(|description| {
                div()
                    .text_color(theme.muted_foreground)
                    .text_size(theme.text_sm)
                    .line_height(px(20.))
                    .child(description)
            })),
    )
}

/// A 12px strip along the inner edge with a muted pill, which shows that the panel can be
/// swiped.
fn swipe_handle(id: &ElementId, direction: DrawerSwipeDirection, theme: &Theme) -> Stateful<Div> {
    let strip = div()
        .id(ElementId::NamedChild(Box::new(id.clone()), "handle".into()))
        .flex()
        .flex_none()
        .cursor(gpui::CursorStyle::OpenHand)
        .active(|style| style.cursor(gpui::CursorStyle::ClosedHand));
    let pill = div().flex_none().rounded_full().bg(theme.muted);
    match direction {
        DrawerSwipeDirection::Down => strip
            .h_3()
            .w_full()
            .justify_center()
            .items_end()
            .child(pill.h_1().w_24()),
        DrawerSwipeDirection::Up => strip
            .h_3()
            .w_full()
            .justify_center()
            .items_start()
            .child(pill.h_1().w_24()),
        DrawerSwipeDirection::Right => strip
            .h_full()
            .w_3()
            .items_center()
            .justify_end()
            .child(pill.h_24().w_1()),
        DrawerSwipeDirection::Left => strip
            .h_full()
            .w_3()
            .items_center()
            .justify_start()
            .child(pill.h_24().w_1()),
    }
}

/// The footer of a [`Drawer`]: a column of full-width children, pushed to the bottom of the
/// panel.
#[derive(IntoElement, Default)]
pub struct DrawerFooter {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(DrawerFooter);
impl_parent_element!(DrawerFooter);

impl DrawerFooter {
    /// Creates an empty footer.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for DrawerFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut footer = div()
            .mt_auto()
            .flex()
            .flex_col()
            .flex_none()
            .gap_2()
            .p_4()
            .pt_0();
        footer.style().refine(&self.style);
        footer.children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let drawer = Drawer::new()
            .id("goal")
            .open(true)
            .swipe_direction(DrawerSwipeDirection::Left)
            .show_swipe_handle(true)
            .modal(false)
            .disable_pointer_dismissal(true)
            .snap_points([
                DrawerSnapPoint::Height(px(496.)),
                DrawerSnapPoint::Fraction(1.),
            ])
            .title("Title")
            .description("Description")
            .footer(DrawerFooter::new())
            .on_close(|_, _| {})
            .child("body");
        assert_eq!(drawer.id, ElementId::Name("goal".into()));
        assert!(drawer.open);
        assert_eq!(drawer.direction, DrawerSwipeDirection::Left);
        assert!(drawer.show_swipe_handle);
        assert!(!drawer.modal);
        assert!(drawer.disable_pointer_dismissal);
        assert_eq!(
            drawer.snap_points,
            vec![
                DrawerSnapPoint::Height(px(496.)),
                DrawerSnapPoint::Fraction(1.)
            ]
        );
        assert!(drawer.title.is_some());
        assert!(drawer.description.is_some());
        assert!(drawer.footer.is_some());
        assert!(drawer.on_close.is_some());
        assert_eq!(drawer.children.len(), 1);
    }

    #[test]
    fn defaults_are_closed_modal_and_down() {
        for drawer in [Drawer::new(), Drawer::default()] {
            assert!(!drawer.open);
            assert_eq!(drawer.direction, DrawerSwipeDirection::Down);
            assert!(!drawer.show_swipe_handle);
            assert!(drawer.modal);
            assert!(!drawer.disable_pointer_dismissal);
            assert!(drawer.snap_points.is_empty());
            assert!(drawer.title.is_none());
            assert!(drawer.description.is_none());
            assert!(drawer.footer.is_none());
            assert!(drawer.on_close.is_none());
            assert!(drawer.children.is_empty());
        }
        let footer = DrawerFooter::new().child("x");
        assert_eq!(footer.children.len(), 1);
    }

    #[test]
    fn side_width_follows_viewport() {
        assert_eq!(side_width(px(1024.)), px(384.));
        assert_eq!(side_width(px(640.)), px(384.));
        assert_eq!(side_width(px(480.)), px(360.));
    }

    #[test]
    fn vertical_headers_are_centered() {
        assert!(header_is_centered(DrawerSwipeDirection::Up));
        assert!(header_is_centered(DrawerSwipeDirection::Down));
        assert!(!header_is_centered(DrawerSwipeDirection::Left));
        assert!(!header_is_centered(DrawerSwipeDirection::Right));
    }

    #[test]
    fn handle_comes_last_for_up_and_left() {
        assert!(handle_is_last(DrawerSwipeDirection::Up));
        assert!(handle_is_last(DrawerSwipeDirection::Left));
        assert!(!handle_is_last(DrawerSwipeDirection::Down));
        assert!(!handle_is_last(DrawerSwipeDirection::Right));
    }
}
