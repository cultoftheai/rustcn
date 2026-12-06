//! shadcn `<Dialog>`: a window overlaid on the page, rendering the content underneath inert.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Div, ElementId, Empty, FocusHandle, FontWeight, MouseButton, Pixels, Size,
    StyleRefinement, Window, anchored, black, div, point, prelude::*, px, relative,
};

use crate::components::alert_dialog::{
    lifecycle::{DialogState, Phase, fade, sync_phase, tab_bindings, trap_focus},
    ring,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::icon::{Icon, IconName};
use crate::overlay::top_layer;
use crate::theme::{ActiveTheme, Theme};

gpui::actions!(dialog, [Close]);

const KEY_CONTEXT: &str = "Dialog";

/// Binds the Escape key that closes an open [`Dialog`], and Tab and Shift-Tab inside it.
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([gpui::KeyBinding::new("escape", Close, Some(KEY_CONTEXT))]);
    cx.bind_keys(tab_bindings(KEY_CONTEXT));
}

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A modal dialog. It is controlled: keep `open` in your view and set it to false in
/// `on_close`. It covers the window with a backdrop, centers its panel and fades in and out.
/// The close button, Escape and a click on the backdrop call `on_close`.
#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    open: bool,
    show_close_button: bool,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    footer: Option<DialogFooter>,
    on_close: Option<CloseHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Dialog);
impl_parent_element!(Dialog);

impl Default for Dialog {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Dialog {
    /// Creates a closed dialog with a close button, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            open: false,
            show_close_button: true,
            title: None,
            description: None,
            footer: None,
            on_close: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id, which keys the dialog state and its animations.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Shows or hides the dialog.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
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

    /// Sets the footer shown along the bottom edge of the panel.
    pub fn footer(mut self, footer: DialogFooter) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Sets the handler called by the close buttons, Escape and a click on the backdrop. Set
    /// `open` to false in it.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| DialogState::new(cx));
        let phase = sync_phase(&state, self.open, window, cx);
        if phase == Phase::Closed {
            return Empty.into_any_element();
        }
        let interactive = phase == Phase::Open;
        let handle = state.read(cx).handle.clone();
        let viewport = window.viewport_size();
        let id = self.id.clone();
        let on_close = self.on_close.clone().filter(|_| interactive);
        let panel = self.panel(interactive, &handle, viewport.width, cx.theme());
        let backdrop = fade(
            &id,
            backdrop(viewport, interactive, on_close).child(panel),
            phase,
        );
        top_layer(anchored().position(point(px(0.), px(0.))).child(backdrop))
            .with_priority(1)
            .into_any_element()
    }
}

impl Dialog {
    fn panel(
        self,
        interactive: bool,
        handle: &FocusHandle,
        viewport_width: Pixels,
        theme: &Theme,
    ) -> Div {
        let Self {
            id,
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
        let mut panel = div()
            .relative()
            .w(panel_width(viewport_width))
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .rounded(theme.radius_xl)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .text_size(theme.text_sm)
            .line_height(px(20.))
            .shadow(ring(theme))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .when(interactive, |panel| {
                trap_focus(panel.occlude().key_context(KEY_CONTEXT), handle)
            })
            .when_some(on_close.clone(), |panel, handler| {
                panel.on_action(move |_: &Close, window, cx| handler(window, cx))
            });
        panel.style().refine(&style);
        let footer = footer.map(|mut footer| {
            footer.close = Some((id.clone(), on_close.clone()));
            footer
        });
        panel
            .children(header(title, description, theme))
            .children(children)
            .children(footer)
            .when(show_close_button, |panel| {
                panel.child(close_button(&id, on_close))
            })
    }
}

/// The 10% black layer over the whole window. While the dialog is open it blocks the page, and a
/// left press on it calls `on_close`.
fn backdrop(viewport: Size<Pixels>, interactive: bool, on_close: Option<CloseHandler>) -> Div {
    div()
        .w(viewport.width)
        .h(viewport.height)
        .flex()
        .items_center()
        .justify_center()
        .bg(black().opacity(0.1))
        .when(interactive, |backdrop| backdrop.occlude())
        .when_some(on_close, |backdrop, handler| {
            backdrop.on_mouse_down(MouseButton::Left, move |_, window, cx| handler(window, cx))
        })
}

/// The panel width: 384px from a 640px viewport (`sm:max-w-sm`), else the viewport minus 32px.
fn panel_width(viewport_width: Pixels) -> Pixels {
    if viewport_width >= px(640.) {
        px(384.)
    } else {
        viewport_width - px(32.)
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
            .gap_2()
            .children(title.map(|title| {
                div()
                    .text_size(theme.text_base)
                    .line_height(relative(1.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(title)
            }))
            .children(description.map(|description| {
                div()
                    .text_size(theme.text_sm)
                    .line_height(px(20.))
                    .text_color(theme.muted_foreground)
                    .child(description)
            })),
    )
}

fn close_button(id: &ElementId, on_close: Option<CloseHandler>) -> Div {
    div().absolute().top_2().right_2().child(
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

/// The footer of a [`Dialog`]: a muted bar along the bottom edge of the panel that lays
/// out its children in a row at the end (in a reversed column below 640px).
#[derive(IntoElement, Default)]
pub struct DialogFooter {
    show_close_button: bool,
    close: Option<(ElementId, Option<CloseHandler>)>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(DialogFooter);
impl_parent_element!(DialogFooter);

impl DialogFooter {
    /// Creates an empty footer without a close button.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an outline "Close" button after the children, which calls `on_close` of the dialog.
    pub fn show_close_button(mut self, show_close_button: bool) -> Self {
        self.show_close_button = show_close_button;
        self
    }
}

impl RenderOnce for DialogFooter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let footer = div()
            .flex()
            .gap_2()
            .mx(px(-16.))
            .mb(px(-16.))
            .p_4()
            .rounded_b(theme.radius_xl)
            .border_t_1()
            .border_color(theme.border)
            .bg(theme.muted.opacity(0.5));
        let mut footer = if footer_is_row(window.viewport_size().width) {
            footer.flex_row().justify_end()
        } else {
            footer.flex_col_reverse()
        };
        footer.style().refine(&self.style);
        let close = self.close;
        footer
            .children(self.children)
            .when(self.show_close_button, |footer| {
                footer.child(footer_close_button(close))
            })
    }
}

/// Whether the footer lays out its children in a row: from a 640px viewport (`sm:`).
fn footer_is_row(viewport_width: Pixels) -> bool {
    viewport_width >= px(640.)
}

fn footer_close_button(close: Option<(ElementId, Option<CloseHandler>)>) -> Button {
    let (id, on_close) = close.unzip();
    Button::new()
        .when_some(id, |button, id| {
            button.id(ElementId::NamedChild(Box::new(id), "footer-close".into()))
        })
        .variant(ButtonVariant::Outline)
        .when_some(on_close.flatten(), |button, handler| {
            button.on_click(move |_, window, cx| handler(window, cx))
        })
        .child("Close")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let dialog = Dialog::new()
            .id("edit")
            .open(true)
            .show_close_button(false)
            .title("Title")
            .description("Description")
            .footer(DialogFooter::new())
            .on_close(|_, _| {})
            .child("body");
        assert_eq!(dialog.id, ElementId::Name("edit".into()));
        assert!(dialog.open);
        assert!(!dialog.show_close_button);
        assert!(dialog.title.is_some());
        assert!(dialog.description.is_some());
        assert!(dialog.footer.is_some());
        assert!(dialog.on_close.is_some());
        assert_eq!(dialog.children.len(), 1);
        let footer = DialogFooter::new().show_close_button(true).child("x");
        assert!(footer.show_close_button);
        assert_eq!(footer.children.len(), 1);
    }

    #[test]
    fn defaults_are_closed_with_a_close_button() {
        for dialog in [Dialog::new(), Dialog::default()] {
            assert!(!dialog.open);
            assert!(dialog.show_close_button);
            assert!(dialog.title.is_none());
            assert!(dialog.description.is_none());
            assert!(dialog.footer.is_none());
            assert!(dialog.on_close.is_none());
            assert!(dialog.children.is_empty());
        }
        let footer = DialogFooter::new();
        assert!(!footer.show_close_button);
        assert!(footer.close.is_none());
    }

    #[test]
    fn panel_width_follows_viewport() {
        assert_eq!(panel_width(px(1024.)), px(384.));
        assert_eq!(panel_width(px(640.)), px(384.));
        assert_eq!(panel_width(px(480.)), px(448.));
    }

    #[test]
    fn footer_is_row_from_640px() {
        assert!(footer_is_row(px(640.)));
        assert!(!footer_is_row(px(639.)));
    }
}
