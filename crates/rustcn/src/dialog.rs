//! shadcn `<Dialog>`: a modal window overlay.

use gpui::{
    AnyElement, App, Div, Empty, FontWeight, MouseButton, StyleRefinement, Window, anchored, black,
    deferred, div, point, prelude::*, px,
};

use crate::theme::{ActiveTheme, Theme};

type CloseHandler = Box<dyn Fn(&mut Window, &mut App)>;

/// A modal dialog. When `open`, it paints above everything else, covers the whole
/// window with a backdrop that blocks clicks to the content below, and centers its panel.
/// It can be placed anywhere in the element tree; it renders nothing when closed.
/// Styling methods apply to the centered panel.
#[derive(IntoElement, Default)]
pub struct Dialog {
    open: bool,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    footer: Option<AnyElement>,
    on_close: Option<CloseHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Dialog);
impl_parent_element!(Dialog);

impl Dialog {
    /// Creates a closed dialog.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows or hides the dialog.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the title slot.
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// Sets the description slot shown below the title.
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    /// Sets the footer slot, right-aligned below the body.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Sets the handler called when the backdrop is clicked.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.open {
            return Empty.into_any_element();
        }
        let overlay = anchored()
            .position(point(px(0.), px(0.)))
            .child(self.backdrop(window, cx));
        deferred(overlay).with_priority(1).into_any_element()
    }
}

impl Dialog {
    fn backdrop(mut self, window: &Window, cx: &App) -> Div {
        let viewport = window.viewport_size();
        let on_close = self.on_close.take();
        div()
            .occlude()
            .w(viewport.width)
            .h(viewport.height)
            .flex()
            .items_center()
            .justify_center()
            .bg(black().opacity(0.8))
            .when_some(on_close, |backdrop, handler| {
                backdrop.on_mouse_down(MouseButton::Left, move |_, window, cx| handler(window, cx))
            })
            .child(self.panel(cx.theme()))
    }

    fn panel(self, theme: &Theme) -> Div {
        let mut panel = div()
            .occlude()
            .flex()
            .flex_col()
            .gap_4()
            .w(px(512.))
            .p_6()
            .rounded(theme.radius_lg)
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_color(theme.foreground)
            .shadow_lg();
        panel.style().refine(&self.style);
        panel
            .child(header(self.title, self.description, theme))
            .children(self.children)
            .children(
                self.footer
                    .map(|footer| div().flex().justify_end().gap_2().child(footer)),
            )
    }
}

fn header(title: Option<AnyElement>, description: Option<AnyElement>, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(title.map(|title| {
            div()
                .text_size(theme.text_lg)
                .font_weight(FontWeight::SEMIBOLD)
                .child(title)
        }))
        .children(description.map(|description| {
            div()
                .text_size(theme.text_sm)
                .text_color(theme.muted_foreground)
                .child(description)
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let dialog = Dialog::new()
            .open(true)
            .title("Title")
            .description("Description")
            .footer("Footer")
            .on_close(|_, _| {})
            .child("Body");
        assert!(dialog.open);
        assert!(dialog.title.is_some());
        assert!(dialog.description.is_some());
        assert!(dialog.footer.is_some());
        assert!(dialog.on_close.is_some());
        assert_eq!(dialog.children.len(), 1);
        assert!(!Dialog::new().open);
    }
}
