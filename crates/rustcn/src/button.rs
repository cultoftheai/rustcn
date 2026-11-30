//! shadcn `<Button>`.

use std::panic::Location;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, Hsla, Stateful, StyleRefinement,
    Window, div, prelude::*, px, transparent_black,
};

use crate::theme::{ActiveTheme, Theme};

/// Visual style of a [`Button`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

/// Height and padding of a [`Button`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
    Icon,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A clickable button. Its id defaults to the call site of [`Button::new`];
/// set [`Button::id`] when creating buttons in a loop.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Button);
impl_parent_element!(Button);

impl Default for Button {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Button {
    /// Creates a primary, medium button identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            disabled: false,
            on_click: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the visual style.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Disables the button: muted look and no click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the click handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = ButtonColors::new(self.variant, theme);
        let base = sized(base(self.id, theme, &colors), self.size);
        let mut root = if self.disabled {
            base.opacity(0.5).cursor_default()
        } else {
            interactive(base, &colors, self.on_click)
        };
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

/// Colors of a button variant.
struct ButtonColors {
    background: Hsla,
    foreground: Hsla,
    border: Hsla,
    hover_background: Hsla,
    hover_underline: bool,
}

impl ButtonColors {
    fn new(variant: ButtonVariant, theme: &Theme) -> Self {
        let filled = |background: Hsla, foreground: Hsla, hover: f32| Self {
            background,
            foreground,
            border: transparent_black(),
            hover_background: background.opacity(hover),
            hover_underline: false,
        };
        match variant {
            ButtonVariant::Primary => filled(theme.primary, theme.primary_foreground, 0.9),
            ButtonVariant::Secondary => filled(theme.secondary, theme.secondary_foreground, 0.8),
            ButtonVariant::Destructive => {
                filled(theme.destructive, theme.destructive_foreground, 0.9)
            }
            ButtonVariant::Outline => Self {
                background: theme.background,
                border: theme.input,
                hover_background: theme.accent,
                ..filled(theme.background, theme.foreground, 1.)
            },
            ButtonVariant::Ghost => Self {
                hover_background: theme.accent,
                ..filled(transparent_black(), theme.foreground, 1.)
            },
            ButtonVariant::Link => Self {
                hover_underline: true,
                ..filled(transparent_black(), theme.primary, 1.)
            },
        }
    }
}

fn base(id: ElementId, theme: &Theme, colors: &ButtonColors) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .gap_2()
        .rounded(theme.radius_md)
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .text_color(colors.foreground)
        .text_size(theme.text_sm)
        .font_weight(FontWeight::MEDIUM)
}

fn sized(button: Stateful<Div>, size: ButtonSize) -> Stateful<Div> {
    match size {
        ButtonSize::Small => button.h(px(32.)).px_3(),
        ButtonSize::Medium => button.h(px(36.)).px_4(),
        ButtonSize::Large => button.h(px(40.)).px_8(),
        ButtonSize::Icon => button.size(px(36.)),
    }
}

fn interactive(
    button: Stateful<Div>,
    colors: &ButtonColors,
    on_click: Option<ClickHandler>,
) -> Stateful<Div> {
    let hover_background = colors.hover_background;
    let hover_underline = colors.hover_underline;
    button
        .cursor_pointer()
        .hover(move |style| {
            let style = style.bg(hover_background);
            if hover_underline {
                style.underline()
            } else {
                style
            }
        })
        .active(|style| style.opacity(0.8))
        .when_some(on_click, |button, handler| button.on_click(handler))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let button = Button::new()
            .id("save")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Large)
            .disabled(true)
            .on_click(|_, _, _| {});
        assert_eq!(button.id, ElementId::Name("save".into()));
        assert_eq!(button.variant, ButtonVariant::Ghost);
        assert_eq!(button.size, ButtonSize::Large);
        assert!(button.disabled);
        assert!(button.on_click.is_some());
    }

    #[test]
    fn defaults() {
        let button = Button::new().child("Save");
        assert_eq!(button.variant, ButtonVariant::Primary);
        assert_eq!(button.size, ButtonSize::Medium);
        assert!(!button.disabled);
        assert_eq!(button.children.len(), 1);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = Button::new();
        let second = Button::new();
        assert_ne!(first.id, second.id);
    }
}
