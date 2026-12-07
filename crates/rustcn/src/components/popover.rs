//! shadcn `<Popover>`: rich content in a panel next to its trigger, opened by a click.

use std::{cell::Cell, panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, BoxShadow, Canvas, Div, ElementId, Entity, FocusHandle, FontWeight,
    KeyBinding, Pixels, Point, SharedString, Size, Stateful, StyleRefinement, Window, anchored,
    black, canvas, div, point, prelude::*, px,
};

use crate::{
    components::hover_card::{bounds_changed, size_changed},
    flip::MARGIN,
    overlay::top_layer,
    theme::{ActiveTheme, Theme},
};

mod placement;
mod state;

use placement::{Placement, origin};
use state::{PopoverState, sync_open};

gpui::actions!(popover, [Close]);

const KEY_CONTEXT: &str = "Popover";

/// Binds escape in the key context "Popover".
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", Close, Some(KEY_CONTEXT))]);
}

/// The side of the trigger a [`PopoverContent`] opens on.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopoverSide {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
}

/// The alignment of a [`PopoverContent`] along the side of the trigger.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopoverAlign {
    Start,
    #[default]
    Center,
    End,
}

type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Action = Rc<dyn Fn(&mut Window, &mut App)>;

/// A panel of rich content that a click on its trigger opens. It is controlled: keep `open`
/// in your view and set it in `on_open_change`. It does not block the page: a click outside,
/// Escape or a second click on the trigger reports `false`. Its id defaults to the call site
/// of [`Popover::new`].
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    open: bool,
    on_open_change: Option<OpenChangeHandler>,
    trigger: Option<AnyElement>,
    content: Option<PopoverContent>,
}

/// The panel of a [`Popover`]: its content, and where it opens. The style attributes style
/// the panel.
pub struct PopoverContent {
    side: PopoverSide,
    align: PopoverAlign,
    side_offset: Pixels,
    align_offset: Pixels,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The title and description at the top of a [`PopoverContent`].
#[derive(IntoElement, Default)]
pub struct PopoverHeader {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The title of a popover, in medium weight.
#[derive(IntoElement, Default)]
pub struct PopoverTitle {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The description of a popover, in muted text.
#[derive(IntoElement, Default)]
pub struct PopoverDescription {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(
    PopoverContent,
    PopoverHeader,
    PopoverTitle,
    PopoverDescription
);
impl_parent_element!(
    PopoverContent,
    PopoverHeader,
    PopoverTitle,
    PopoverDescription
);

impl Default for Popover {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Popover {
    /// Creates a closed popover identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            open: false,
            on_open_change: None,
            trigger: None,
            content: None,
        }
    }

    /// Overrides the element id, which keys the popover state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Shows or hides the content.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the handler called with the new state when the trigger is clicked, and with
    /// `false` when the popover closes. Store the value and pass it to [`Popover::open`].
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Sets the element that opens the popover. It must not handle clicks itself.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Sets the content. A popover has one content: a second call replaces the first.
    pub fn child(mut self, content: PopoverContent) -> Self {
        self.content = Some(content);
        self
    }
}

impl Default for PopoverContent {
    fn default() -> Self {
        Self::new()
    }
}

impl PopoverContent {
    /// Creates an empty panel that opens 4px below its trigger, centered on it.
    pub fn new() -> Self {
        Self {
            side: PopoverSide::default(),
            align: PopoverAlign::default(),
            side_offset: px(4.),
            align_offset: px(0.),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets the side of the trigger the panel opens on.
    pub fn side(mut self, side: PopoverSide) -> Self {
        self.side = side;
        self
    }

    /// Sets the alignment of the panel along the side of the trigger.
    pub fn align(mut self, align: PopoverAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets the gap between the trigger and the panel.
    pub fn side_offset(mut self, offset: Pixels) -> Self {
        self.side_offset = offset;
        self
    }

    /// Sets the inset of a panel aligned to the start or the end of the trigger.
    pub fn align_offset(mut self, offset: Pixels) -> Self {
        self.align_offset = offset;
        self
    }

    fn placement(&self) -> Placement {
        Placement {
            side: self.side,
            align: self.align,
            side_offset: self.side_offset,
            align_offset: self.align_offset,
        }
    }
}

impl PopoverHeader {
    /// Creates an empty header.
    pub fn new() -> Self {
        Self::default()
    }
}

impl PopoverTitle {
    /// Creates an empty title.
    pub fn new() -> Self {
        Self::default()
    }
}

impl PopoverDescription {
    /// Creates an empty description.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| PopoverState::new(cx));
        sync_open(&state, self.open, window, cx);
        let popup = self.content.filter(|_| self.open).map(|content| {
            let close = close_handler(self.on_open_change.clone());
            popup(&self.id, &state, content, close, window, cx)
        });
        let toggle = toggle_handler(self.on_open_change, self.open);
        trigger(&self.id, self.trigger, self.open, &state, toggle, cx).children(popup)
    }
}

impl RenderOnce for PopoverHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut header = div()
            .flex()
            .flex_col()
            .gap_0p5()
            .text_size(cx.theme().text_sm);
        header.style().refine(&self.style);
        header.children(self.children)
    }
}

impl RenderOnce for PopoverTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut title = div().font_weight(FontWeight::MEDIUM);
        title.style().refine(&self.style);
        title.children(self.children)
    }
}

impl RenderOnce for PopoverDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut description = div().text_color(cx.theme().muted_foreground);
        description.style().refine(&self.style);
        description.children(self.children)
    }
}

/// The handler that reports the opposite of `open` to `on_open_change`.
fn toggle_handler(on_open_change: Option<OpenChangeHandler>, open: bool) -> Option<Action> {
    on_open_change.map(|handler| -> Action {
        Rc::new(move |window: &mut Window, cx: &mut App| handler(!open, window, cx))
    })
}

/// The handler that reports `false` to `on_open_change`.
fn close_handler(on_open_change: Option<OpenChangeHandler>) -> Action {
    Rc::new(move |window, cx| {
        if let Some(handler) = &on_open_change {
            handler(false, window, cx);
        }
    })
}

/// The clickable wrapper of the trigger. A click toggles the popover, and the wrapper stores
/// the trigger bounds that the panel opens against. While open, a change of the bounds (a
/// scrolled page) asks for a new frame, so the panel follows its trigger. It adds no size or
/// style.
fn trigger(
    id: &ElementId,
    trigger: Option<AnyElement>,
    open: bool,
    state: &Entity<PopoverState>,
    toggle: Option<Action>,
    cx: &App,
) -> Stateful<Div> {
    let bounds = state.read(cx).trigger_bounds.clone();
    div()
        .on_children_prepainted(move |children, window, _| {
            let Some(&measured) = children.first() else {
                return;
            };
            if bounds_changed(bounds.get(), measured) {
                bounds.set(Some(measured));
                if open {
                    window.request_animation_frame();
                }
            }
        })
        .id(child_id(id, "trigger"))
        .flex()
        .when_some(toggle, |wrapper, toggle| {
            wrapper.on_click(move |_, window, cx| toggle(window, cx))
        })
        .children(trigger)
}

/// The panel above the page: at its place next to the trigger once the trigger and the panel
/// are measured, and invisible until then.
fn popup(
    id: &ElementId,
    state: &Entity<PopoverState>,
    content: PopoverContent,
    close: Action,
    window: &mut Window,
    cx: &App,
) -> AnyElement {
    let state = state.read(cx);
    let (trigger, measured) = (state.trigger_bounds.clone(), state.content_size.clone());
    let position = trigger
        .get()
        .zip(measured.get())
        .map(|(trigger, size)| origin(content.placement(), trigger, size, window.viewport_size()));
    let panel = panel(id, content, cx.theme()).child(content_probe(measured));
    let panel = dismissable(
        keyboard(panel, &state.handle, close.clone()),
        trigger,
        close,
    );
    let panel = match position {
        Some(_) => panel.into_any_element(),
        None => {
            window.request_animation_frame();
            div().opacity(0.).child(panel).into_any_element()
        }
    };
    above_page(position.unwrap_or_default(), panel)
}

/// The panel with its base styles, the user style and the children.
fn panel(id: &ElementId, content: PopoverContent, theme: &Theme) -> Stateful<Div> {
    let mut panel = div()
        .id(child_id(id, "panel"))
        .relative()
        .flex()
        .flex_col()
        .w(px(288.))
        .gap_2p5()
        .p_2p5()
        .rounded(theme.radius_lg)
        .bg(theme.popover)
        .text_color(theme.popover_foreground)
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .shadow(content_shadow(theme))
        .occlude();
    panel.style().refine(&content.style);
    panel.children(content.children)
}

/// The key context, focus and Escape action of the panel.
fn keyboard(panel: Stateful<Div>, handle: &FocusHandle, close: Action) -> Stateful<Div> {
    panel
        .key_context(KEY_CONTEXT)
        .track_focus(handle)
        .on_action(move |_: &Close, window, cx| close(window, cx))
}

/// Closes the popover on a mouse down outside the panel and outside the trigger, whose own
/// click toggles it.
fn dismissable(
    panel: Stateful<Div>,
    trigger: Rc<Cell<Option<Bounds<Pixels>>>>,
    close: Action,
) -> Stateful<Div> {
    panel.on_mouse_down_out(move |event, window, cx| {
        let on_trigger = trigger
            .get()
            .is_some_and(|bounds| bounds.contains(&event.position));
        if !on_trigger {
            close(window, cx);
        }
    })
}

/// An empty layer over the panel that stores its size and asks for a new frame when it
/// changes.
fn content_probe(stored: Rc<Cell<Option<Size<Pixels>>>>) -> Canvas<()> {
    canvas(
        move |bounds, window, _| {
            if size_changed(stored.get(), bounds.size) {
                stored.set(Some(bounds.size));
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Draws the panel above the rest of the window at `position`, kept 5px inside the window
/// like Base UI's `collisionPadding`.
fn above_page(position: Point<Pixels>, panel: AnyElement) -> AnyElement {
    top_layer(
        anchored()
            .position(position)
            .snap_to_window_with_margin(MARGIN)
            .child(panel),
    )
    .with_priority(1)
    .into_any_element()
}

fn child_id(id: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(Box::new(id.clone()), name.into())
}

/// The `ring-1 ring-foreground/10` ring and the `shadow-md` shadow of the panel.
fn content_shadow(theme: &Theme) -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: theme.foreground.opacity(0.1),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(1.),
        },
        BoxShadow {
            color: black().opacity(0.1),
            offset: point(px(0.), px(4.)),
            blur_radius: px(6.),
            spread_radius: px(-1.),
        },
        BoxShadow {
            color: black().opacity(0.1),
            offset: point(px(0.), px(2.)),
            blur_radius: px(4.),
            spread_radius: px(-2.),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_follow_shadcn() {
        let popover = Popover::new();
        assert!(!popover.open);
        assert!(popover.on_open_change.is_none());
        assert!(popover.trigger.is_none());
        assert!(popover.content.is_none());
        let content = PopoverContent::new();
        assert_eq!(content.side, PopoverSide::Bottom);
        assert_eq!(content.align, PopoverAlign::Center);
        assert_eq!(content.side_offset, px(4.));
        assert_eq!(content.align_offset, px(0.));
        assert!(content.children.is_empty());
    }

    #[test]
    fn setters_store_values() {
        let popover = Popover::new()
            .id("dimensions")
            .open(true)
            .on_open_change(|_, _, _| {})
            .trigger("Open")
            .child(PopoverContent::new().child("First"))
            .child(
                PopoverContent::new()
                    .side(PopoverSide::Left)
                    .align(PopoverAlign::End)
                    .side_offset(px(8.))
                    .align_offset(px(2.))
                    .child(
                        PopoverHeader::new()
                            .child(PopoverTitle::new().child("Title"))
                            .child(PopoverDescription::new().child("Description")),
                    )
                    .child("Fields"),
            );
        assert_eq!(popover.id, ElementId::Name("dimensions".into()));
        assert!(popover.open);
        assert!(popover.on_open_change.is_some());
        assert!(popover.trigger.is_some());
        let content = popover.content.expect("content was not stored");
        assert_eq!(content.side, PopoverSide::Left);
        assert_eq!(content.align, PopoverAlign::End);
        assert_eq!(content.side_offset, px(8.));
        assert_eq!(content.align_offset, px(2.));
        assert_eq!(content.children.len(), 2);
        let header = PopoverHeader::new().child("A").child("B");
        let title = PopoverTitle::new().child("Title");
        let description = PopoverDescription::new().child("A").child("B").child("C");
        assert_eq!(header.children.len(), 2);
        assert_eq!(title.children.len(), 1);
        assert_eq!(description.children.len(), 3);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = Popover::new();
        let second = Popover::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn content_shadow_is_ring_and_md_shadow() {
        let theme = Theme::light();
        let values: Vec<_> = content_shadow(&theme)
            .iter()
            .map(|shadow| {
                (
                    shadow.color,
                    shadow.offset,
                    shadow.blur_radius,
                    shadow.spread_radius,
                )
            })
            .collect();
        assert_eq!(
            values,
            vec![
                (
                    theme.foreground.opacity(0.1),
                    point(px(0.), px(0.)),
                    px(0.),
                    px(1.)
                ),
                (black().opacity(0.1), point(px(0.), px(4.)), px(6.), px(-1.)),
                (black().opacity(0.1), point(px(0.), px(2.)), px(4.), px(-2.)),
            ]
        );
    }
}
