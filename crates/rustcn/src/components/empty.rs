//! shadcn `<Empty>` and its parts: a centered empty state with a media, a title, a description and content.

use gpui::{
    AnyElement, App, Div, FontWeight, StyleRefinement, Window, div, prelude::*, px, relative,
};

use crate::theme::{ActiveTheme, Theme};

/// The look of an [`EmptyMedia`]: the bare child (Default) or a muted square behind an icon.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmptyMediaVariant {
    #[default]
    Default,
    Icon,
}

/// A centered column that shows an empty state, with 24px padding and a dashed border style.
/// Add `border_1` to show the border.
#[derive(IntoElement, Default)]
pub struct Empty {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The centered column of the media, the title and the description, at most 384px wide.
#[derive(IntoElement, Default)]
pub struct EmptyHeader {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The icon, avatar or image above the title.
#[derive(IntoElement, Default)]
pub struct EmptyMedia {
    variant: EmptyMediaVariant,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The medium title of an [`Empty`].
#[derive(IntoElement, Default)]
pub struct EmptyTitle {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The muted description of an [`Empty`], below its title.
#[derive(IntoElement, Default)]
pub struct EmptyDescription {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The centered column of the actions below the header, at most 384px wide.
#[derive(IntoElement, Default)]
pub struct EmptyContent {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(
    Empty,
    EmptyHeader,
    EmptyMedia,
    EmptyTitle,
    EmptyDescription,
    EmptyContent,
);
impl_parent_element!(
    Empty,
    EmptyHeader,
    EmptyMedia,
    EmptyTitle,
    EmptyDescription,
    EmptyContent,
);

impl Empty {
    /// Creates an empty state without children.
    pub fn new() -> Self {
        Self::default()
    }
}

impl EmptyHeader {
    /// Creates an empty header.
    pub fn new() -> Self {
        Self::default()
    }
}

impl EmptyMedia {
    /// Creates a media of the default variant.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the variant.
    pub fn variant(mut self, variant: EmptyMediaVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl EmptyTitle {
    /// Creates an empty title.
    pub fn new() -> Self {
        Self::default()
    }
}

impl EmptyDescription {
    /// Creates an empty description.
    pub fn new() -> Self {
        Self::default()
    }
}

impl EmptyContent {
    /// Creates an empty content.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for Empty {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = frame(cx.theme());
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for EmptyHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut header = centered_column().gap_2();
        header.style().refine(&self.style);
        header.children(self.children)
    }
}

impl RenderOnce for EmptyMedia {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut media = media_base(self.variant, cx.theme());
        media.style().refine(&self.style);
        media.children(self.children)
    }
}

impl RenderOnce for EmptyTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut title = div()
            .w_full()
            .text_size(cx.theme().text_sm)
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM);
        title.style().refine(&self.style);
        title.children(self.children)
    }
}

impl RenderOnce for EmptyDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut description = div()
            .w_full()
            .text_size(theme.text_sm)
            .line_height(relative(1.625))
            .text_color(theme.muted_foreground);
        description.style().refine(&self.style);
        description.children(self.children)
    }
}

impl RenderOnce for EmptyContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut content = centered_column()
            .min_w_0()
            .gap_2p5()
            .text_size(cx.theme().text_sm);
        content.style().refine(&self.style);
        content.children(self.children)
    }
}

/// The root box: a full width column that centers its children, padded by 24px, with a dashed
/// border style in the border color and no border width.
fn frame(theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .flex_1()
        .items_center()
        .justify_center()
        .text_center()
        .gap_4()
        .p_6()
        .rounded(theme.radius_xl)
        .border_dashed()
        .border_color(theme.border)
}

/// A column that centers its children, 384px wide (`max-w-sm`) or narrower in a narrower parent.
/// The pixel width lets GPUI wrap the text of the children before it knows the parent width.
fn centered_column() -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .w(px(384.))
        .max_w_full()
}

/// A box that keeps its size, centers its child and keeps 8px below it, with the muted square
/// of the icon variant.
fn media_base(variant: EmptyMediaVariant, theme: &Theme) -> Div {
    let media = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .mb_2();
    match variant {
        EmptyMediaVariant::Default => media,
        EmptyMediaVariant::Icon => media
            .size(px(32.))
            .rounded(theme.radius_lg)
            .bg(theme.muted)
            .text_color(theme.foreground),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_variant_defaults_to_default_and_is_stored() {
        assert_eq!(EmptyMedia::new().variant, EmptyMediaVariant::Default);
        assert_eq!(
            EmptyMedia::new().variant(EmptyMediaVariant::Icon).variant,
            EmptyMediaVariant::Icon
        );
    }
}
