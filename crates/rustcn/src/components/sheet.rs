//! shadcn `<Sheet>`: a dialog that slides in from an edge of the window, to show content that
//! complements the page.

mod slide;

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Div, ElementId, Empty, FocusHandle, FontWeight, MouseButton, Pixels, Size,
    StyleRefinement, Window, anchored, black, div, point, prelude::*, px,
};

use crate::components::alert_dialog::lifecycle::{
    DialogState, Phase, fade, sync_phase, tab_bindings, trap_focus,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::{Icon, IconName};
use crate::overlay::top_layer;
use crate::theme::{ActiveTheme, Theme};

gpui::actions!(sheet, [Close]);

const KEY_CONTEXT: &str = "Sheet";

/// Binds the Escape key that closes an open [`Sheet`], and Tab and Shift-Tab inside it.
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([gpui::KeyBinding::new("escape", Close, Some(KEY_CONTEXT))]);
    cx.bind_keys(tab_bindings(KEY_CONTEXT));
}

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// The edge of the window where a [`Sheet`] appears.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetSide {
    Top,
    #[default]
    Right,
    Bottom,
    Left,
}

/// A modal panel along an edge of the window. It is controlled: keep `open` in your view and
/// set it to false in `on_close`. It covers the window with a backdrop, slides its panel in
/// from the edge and fades in and out. The close button, Escape and a click on the backdrop
/// call `on_close`.
#[derive(IntoElement)]
pub struct Sheet {
    id: ElementId,
    open: bool,
    side: SheetSide,
    show_close_button: bool,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    footer: Option<SheetFooter>,
    on_close: Option<CloseHandler>,
    in_place: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Sheet);
impl_parent_element!(Sheet);

impl Default for Sheet {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Sheet {
    /// Creates a closed sheet on the right with a close button, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            open: false,
            side: SheetSide::default(),
            show_close_button: true,
            title: None,
            description: None,
            footer: None,
            on_close: None,
            in_place: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Paints the sheet where it is in the tree instead of in GPUI's deferred pass, so a popup
    /// inside it (a `DropdownMenu`) can open: GPUI panics on a deferred draw inside another.
    /// The caller must paint the sheet after the content it covers.
    pub(crate) fn in_place(mut self) -> Self {
        self.in_place = true;
        self
    }

    /// Overrides the element id, which keys the sheet state and its animations.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Shows or hides the sheet.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the edge of the window where the sheet appears.
    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    /// Shows or hides the X button in the top right corner, which calls `on_close`.
    pub fn show_close_button(mut self, show_close_button: bool) -> Self {
        self.show_close_button = show_close_button;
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
    pub fn footer(mut self, footer: SheetFooter) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Sets the handler called by the close button, Escape and a click on the backdrop. Set
    /// `open` to false in it.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Sheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| DialogState::new(cx));
        let phase = sync_phase(&state, self.open, window, cx);
        if phase == Phase::Closed {
            return Empty.into_any_element();
        }
        let inset = slide::sync(&self.id, phase, window, cx);
        let interactive = phase == Phase::Open;
        let handle = state.read(cx).handle.clone();
        let viewport = window.viewport_size();
        let id = self.id.clone();
        let in_place = self.in_place;
        let on_close = self.on_close.clone().filter(|_| interactive);
        let panel = self.panel(interactive, &handle, viewport, inset, cx.theme());
        let backdrop = fade(
            &id,
            backdrop(viewport, interactive, on_close).child(panel),
            phase,
        );
        let overlay = anchored().position(point(px(0.), px(0.))).child(backdrop);
        if in_place {
            return overlay.into_any_element();
        }
        top_layer(overlay).with_priority(1).into_any_element()
    }
}

impl Sheet {
    fn panel(
        self,
        interactive: bool,
        handle: &FocusHandle,
        viewport: Size<Pixels>,
        inset: Pixels,
        theme: &Theme,
    ) -> Div {
        let Self {
            id,
            side,
            show_close_button,
            title,
            description,
            footer,
            on_close,
            style,
            children,
            ..
        } = self;
        let on_close = on_close.filter(|_| interactive);
        let mut panel = placed(base(theme), side, viewport, inset)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .when(interactive, |panel| {
                trap_focus(panel.occlude().key_context(KEY_CONTEXT), handle)
            })
            .when_some(on_close.clone(), |panel, handler| {
                panel.on_action(move |_: &Close, window, cx| handler(window, cx))
            });
        panel.style().refine(&style);
        panel
            .children(header(title, description, theme))
            .children(children)
            .children(footer.map(footer_area))
            .when(show_close_button, |panel| {
                panel.child(close_button(&id, on_close))
            })
    }
}

/// The 10% black layer over the whole window. While the sheet is open it blocks the page, and a
/// left press on it calls `on_close`.
fn backdrop(viewport: Size<Pixels>, interactive: bool, on_close: Option<CloseHandler>) -> Div {
    div()
        .relative()
        .w(viewport.width)
        .h(viewport.height)
        .bg(black().opacity(0.1))
        .when(interactive, |backdrop| backdrop.occlude())
        .when_some(on_close, |backdrop, handler| {
            backdrop.on_mouse_down(MouseButton::Left, move |_, window, cx| handler(window, cx))
        })
}

/// The panel styles that do not depend on the side.
fn base(theme: &Theme) -> Div {
    div()
        .absolute()
        .flex()
        .flex_col()
        .gap_4()
        .bg(theme.popover)
        .text_color(theme.popover_foreground)
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .shadow_lg()
        .border_color(theme.border)
}

/// Puts the panel along the edge of `side`, `inset` away from it, with a border on its inner
/// edge.
fn placed(panel: Div, side: SheetSide, viewport: Size<Pixels>, inset: Pixels) -> Div {
    match side {
        SheetSide::Right => panel
            .top_0()
            .right(inset)
            .h(viewport.height)
            .w(side_width(viewport.width))
            .border_l_1(),
        SheetSide::Left => panel
            .top_0()
            .left(inset)
            .h(viewport.height)
            .w(side_width(viewport.width))
            .border_r_1(),
        SheetSide::Top => panel.left_0().top(inset).w(viewport.width).border_b_1(),
        SheetSide::Bottom => panel.left_0().bottom(inset).w(viewport.width).border_t_1(),
    }
}

/// The width of a left or right panel: 3/4 of the viewport, at most 384px from a 640px
/// viewport (`w-3/4 sm:max-w-sm`).
fn side_width(viewport_width: Pixels) -> Pixels {
    let width = viewport_width * 0.75;
    if viewport_width >= px(640.) {
        width.min(px(384.))
    } else {
        width
    }
}

fn header(
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    theme: &Theme,
) -> Option<Div> {
    if title.is_none() && description.is_none() {
        return None;
    }
    Some(
        div()
            .flex()
            .flex_col()
            .gap_0p5()
            .p_4()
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

/// A box that takes the free height of the panel and holds the footer, whose `mt_auto` pushes
/// it to the bottom. With the panel gap, `mt_auto` alone leaves the footer one gap too high
/// in GPUI.
fn footer_area(footer: SheetFooter) -> Div {
    div().flex_1().flex().flex_col().child(footer)
}

fn close_button(id: &ElementId, on_close: Option<CloseHandler>) -> Div {
    div().absolute().top_3().right_3().child(
        Button::new()
            .id(ElementId::NamedChild(Box::new(id.clone()), "close".into()))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSmall)
            .child(Icon::new(IconName::X))
            .when_some(on_close, |button, handler| {
                button.on_click(move |_, window, cx| handler(window, cx))
            }),
    )
}

/// The footer of a [`Sheet`]: a column of full-width children, pushed to the bottom of the
/// panel.
#[derive(IntoElement, Default)]
pub struct SheetFooter {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(SheetFooter);
impl_parent_element!(SheetFooter);

impl SheetFooter {
    /// Creates an empty footer.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for SheetFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut footer = div().mt_auto().flex().flex_col().gap_2().p_4();
        footer.style().refine(&self.style);
        footer.children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let sheet = Sheet::new()
            .id("edit")
            .open(true)
            .side(SheetSide::Left)
            .show_close_button(false)
            .title("Title")
            .description("Description")
            .footer(SheetFooter::new())
            .on_close(|_, _| {})
            .child("body");
        assert_eq!(sheet.id, ElementId::Name("edit".into()));
        assert!(sheet.open);
        assert_eq!(sheet.side, SheetSide::Left);
        assert!(!sheet.show_close_button);
        assert!(sheet.title.is_some());
        assert!(sheet.description.is_some());
        assert!(sheet.footer.is_some());
        assert!(sheet.on_close.is_some());
        assert_eq!(sheet.children.len(), 1);
    }

    #[test]
    fn defaults_are_closed_on_the_right_with_a_close_button() {
        for sheet in [Sheet::new(), Sheet::default()] {
            assert!(!sheet.open);
            assert_eq!(sheet.side, SheetSide::Right);
            assert!(sheet.show_close_button);
            assert!(sheet.title.is_none());
            assert!(sheet.description.is_none());
            assert!(sheet.footer.is_none());
            assert!(sheet.on_close.is_none());
            assert!(sheet.children.is_empty());
        }
        let footer = SheetFooter::new().child("x");
        assert_eq!(footer.children.len(), 1);
    }

    #[test]
    fn side_width_follows_viewport() {
        assert_eq!(side_width(px(1024.)), px(384.));
        assert_eq!(side_width(px(640.)), px(384.));
        assert_eq!(side_width(px(480.)), px(360.));
    }
}
