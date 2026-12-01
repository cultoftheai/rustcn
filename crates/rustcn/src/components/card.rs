//! shadcn `<Card>` and its parts: a header with a title, a description and an action, a content and a footer.

use gpui::{
    AlignSelf, AnyElement, App, BoxShadow, Div, FontWeight, Pixels, StyleRefinement, Window, div,
    point, prelude::*, px,
};

use crate::theme::{ActiveTheme, Theme};

/// The inset and gaps of a [`Card`]: 16px (Default) or 12px (Small), and the title size.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardSize {
    #[default]
    Default,
    Small,
}

/// A child of a [`Card`].
pub enum CardChild {
    Header(CardHeader),
    Content(CardContent),
    Footer(CardFooter),
    /// Any other element (an image, a div), shown as it is, without the card inset.
    Element(AnyElement),
}

/// A child of a [`CardHeader`].
pub enum CardHeaderChild {
    Title(CardTitle),
    Description(CardDescription),
    Action(CardAction),
}

/// A rounded box in the card color with a header, a content and a footer.
#[derive(IntoElement, Default)]
pub struct Card {
    size: CardSize,
    spacing: Option<Pixels>,
    style: StyleRefinement,
    children: Vec<CardChild>,
}

/// The top section of a [`Card`]: its titles and descriptions, with the actions at the right.
#[derive(Default)]
pub struct CardHeader {
    style: StyleRefinement,
    children: Vec<CardHeaderChild>,
}

/// The medium title of a [`Card`].
#[derive(Default)]
pub struct CardTitle {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The muted description of a [`Card`], below its title.
#[derive(Default)]
pub struct CardDescription {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// An element at the top right of a [`CardHeader`], beside the title and description.
#[derive(Default)]
pub struct CardAction {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The main section of a [`Card`], inset on the left and right.
#[derive(Default)]
pub struct CardContent {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The bottom row of a [`Card`], on a muted background under a border.
#[derive(Default)]
pub struct CardFooter {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(
    Card,
    CardHeader,
    CardTitle,
    CardDescription,
    CardAction,
    CardContent,
    CardFooter,
);
impl_parent_element!(
    CardTitle,
    CardDescription,
    CardAction,
    CardContent,
    CardFooter,
);

impl From<CardHeader> for CardChild {
    fn from(header: CardHeader) -> Self {
        Self::Header(header)
    }
}

impl From<CardContent> for CardChild {
    fn from(content: CardContent) -> Self {
        Self::Content(content)
    }
}

impl From<CardFooter> for CardChild {
    fn from(footer: CardFooter) -> Self {
        Self::Footer(footer)
    }
}

impl<E: IntoElement> From<E> for CardChild {
    fn from(element: E) -> Self {
        Self::Element(element.into_any_element())
    }
}

impl From<CardTitle> for CardHeaderChild {
    fn from(title: CardTitle) -> Self {
        Self::Title(title)
    }
}

impl From<CardDescription> for CardHeaderChild {
    fn from(description: CardDescription) -> Self {
        Self::Description(description)
    }
}

impl From<CardAction> for CardHeaderChild {
    fn from(action: CardAction) -> Self {
        Self::Action(action)
    }
}

impl Card {
    /// Creates an empty card of the default size.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the size.
    pub fn size(mut self, size: CardSize) -> Self {
        self.size = size;
        self
    }

    /// Overrides the inset and the gaps of the size (shadcn `--card-spacing`). The title keeps
    /// the text size of the size.
    pub fn spacing(mut self, spacing: Pixels) -> Self {
        self.spacing = Some(spacing);
        self
    }

    /// Adds a header, a content, a footer or any other element.
    pub fn child(mut self, child: impl Into<CardChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds headers, contents, footers or other elements.
    pub fn children(mut self, children: impl IntoIterator<Item = impl Into<CardChild>>) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl CardHeader {
    /// Creates an empty header.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a title, a description or an action.
    pub fn child(mut self, child: impl Into<CardHeaderChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds titles, descriptions or actions.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<CardHeaderChild>>,
    ) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl CardTitle {
    /// Creates an empty title.
    pub fn new() -> Self {
        Self::default()
    }
}

impl CardDescription {
    /// Creates an empty description.
    pub fn new() -> Self {
        Self::default()
    }
}

impl CardAction {
    /// Creates an empty action.
    pub fn new() -> Self {
        Self::default()
    }
}

impl CardContent {
    /// Creates an empty content.
    pub fn new() -> Self {
        Self::default()
    }
}

impl CardFooter {
    /// Creates an empty footer.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for Card {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let metrics = metrics(self.size, self.spacing, theme);
        let has_footer = has_footer(&self.children);
        let mut root = frame(&metrics, has_footer, theme);
        root.style().refine(&self.style);
        root.children(
            self.children
                .into_iter()
                .map(|child| child.render(&metrics, theme)),
        )
    }
}

impl CardChild {
    /// Renders the child with the spacing of its card. Other elements are returned unchanged.
    fn render(self, metrics: &CardMetrics, theme: &Theme) -> AnyElement {
        match self {
            Self::Header(header) => header.render(metrics, theme).into_any_element(),
            Self::Content(content) => content.render(metrics).into_any_element(),
            Self::Footer(footer) => footer.render(metrics, theme).into_any_element(),
            Self::Element(element) => element,
        }
    }
}

impl CardHeader {
    /// A row of the text column and, at its right, the actions.
    fn render(self, metrics: &CardMetrics, theme: &Theme) -> Div {
        let mut header = div()
            .flex()
            .items_start()
            .gap_1()
            .px(metrics.spacing)
            .rounded_t(theme.radius_xl);
        header.style().refine(&self.style);
        let (text, actions) = split_header(self.children, metrics, theme);
        header.child(text_column(text)).children(actions)
    }
}

impl CardTitle {
    /// Medium text in the title size of the card.
    fn render(self, metrics: &CardMetrics) -> Div {
        let mut title = div()
            .text_size(metrics.title_text)
            .line_height(metrics.title_line_height)
            .font_weight(FontWeight::MEDIUM);
        title.style().refine(&self.style);
        title.children(self.children)
    }
}

impl CardDescription {
    /// Small muted text.
    fn render(self, theme: &Theme) -> Div {
        let mut description = div()
            .text_color(theme.muted_foreground)
            .text_size(theme.text_sm)
            .line_height(px(20.));
        description.style().refine(&self.style);
        description.children(self.children)
    }
}

impl CardAction {
    /// A box that keeps its width, at the top of the header row.
    fn render(self) -> Div {
        let mut action = div().flex_none();
        action.style().align_self = Some(AlignSelf::FlexStart);
        action.style().refine(&self.style);
        action.children(self.children)
    }
}

impl CardContent {
    /// The children, inset by the spacing on the left and right.
    fn render(self, metrics: &CardMetrics) -> Div {
        let mut content = div().px(metrics.spacing);
        content.style().refine(&self.style);
        content.children(self.children)
    }
}

impl CardFooter {
    /// A row on a muted background under a top border, padded by the spacing.
    fn render(self, metrics: &CardMetrics, theme: &Theme) -> Div {
        let mut footer = div()
            .flex()
            .items_center()
            .p(metrics.spacing)
            .bg(theme.muted.opacity(0.5))
            .border_t_1()
            .border_color(theme.border)
            .rounded_b(theme.radius_xl);
        footer.style().refine(&self.style);
        footer.children(self.children)
    }
}

/// Splits the header children into the titles and descriptions, in the order they were added,
/// and the actions.
fn split_header(
    children: Vec<CardHeaderChild>,
    metrics: &CardMetrics,
    theme: &Theme,
) -> (Vec<Div>, Vec<Div>) {
    let mut text = Vec::new();
    let mut actions = Vec::new();
    for child in children {
        match child {
            CardHeaderChild::Title(title) => text.push(title.render(metrics)),
            CardHeaderChild::Description(description) => text.push(description.render(theme)),
            CardHeaderChild::Action(action) => actions.push(action.render()),
        }
    }
    (text, actions)
}

/// The column of the titles and descriptions, which fills the header row.
fn text_column(children: Vec<Div>) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap_1()
        .children(children)
}

/// The box of a card: a column of its sections, spaced and padded by the spacing, without
/// bottom padding when it has a footer.
fn frame(metrics: &CardMetrics, has_footer: bool, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(metrics.spacing)
        .py(metrics.spacing)
        .overflow_hidden()
        .rounded(theme.radius_xl)
        .bg(theme.card)
        .text_color(theme.card_foreground)
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .shadow(ring(theme))
        .when(has_footer, |root| root.pb_0())
}

/// The 1px ring around a card, in the foreground color at 10%.
fn ring(theme: &Theme) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: theme.foreground.opacity(0.1),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(1.),
    }]
}

/// Dimensions of a card.
#[derive(Clone, Copy, Debug, PartialEq)]
struct CardMetrics {
    spacing: Pixels,
    title_text: Pixels,
    title_line_height: Pixels,
}

/// The spacing of the size, or `spacing` when set, and the title size of the size.
fn metrics(size: CardSize, spacing: Option<Pixels>, theme: &Theme) -> CardMetrics {
    let sized = match size {
        CardSize::Default => CardMetrics {
            spacing: px(16.),
            title_text: theme.text_base,
            title_line_height: px(22.),
        },
        CardSize::Small => CardMetrics {
            spacing: px(12.),
            title_text: theme.text_sm,
            title_line_height: px(19.25),
        },
    };
    CardMetrics {
        spacing: spacing.unwrap_or(sized.spacing),
        ..sized
    }
}

/// Whether a card has a footer, which removes its bottom padding.
fn has_footer(children: &[CardChild]) -> bool {
    children
        .iter()
        .any(|child| matches!(child, CardChild::Footer(_)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let card = Card::new();
        assert_eq!(card.size, CardSize::Default);
        assert_eq!(card.spacing, None);
        assert!(card.children.is_empty());
        assert!(CardHeader::new().children.is_empty());
        assert!(CardTitle::new().children.is_empty());
        assert!(CardDescription::new().children.is_empty());
        assert!(CardAction::new().children.is_empty());
        assert!(CardContent::new().children.is_empty());
        assert!(CardFooter::new().children.is_empty());
    }

    #[test]
    fn setters_store_values() {
        let card = Card::new()
            .size(CardSize::Small)
            .spacing(px(24.))
            .child(
                CardHeader::new()
                    .child(CardTitle::new().child("Title"))
                    .child(CardDescription::new().child("Description"))
                    .children([CardAction::new().child("Action")]),
            )
            .child(CardContent::new().child("Content"))
            .child(CardFooter::new().child("Footer"))
            .children([div()]);
        assert_eq!(card.size, CardSize::Small);
        assert_eq!(card.spacing, Some(px(24.)));
        assert_eq!(card.children.len(), 4);
        let CardChild::Header(header) = &card.children[0] else {
            panic!("the first child is not a header");
        };
        assert!(matches!(header.children[0], CardHeaderChild::Title(_)));
        assert!(matches!(
            header.children[1],
            CardHeaderChild::Description(_)
        ));
        assert!(matches!(header.children[2], CardHeaderChild::Action(_)));
        assert!(matches!(card.children[1], CardChild::Content(_)));
        assert!(matches!(card.children[2], CardChild::Footer(_)));
        assert!(matches!(card.children[3], CardChild::Element(_)));
    }

    #[test]
    fn ring_is_foreground_at_10_percent() {
        for theme in [Theme::light(), Theme::dark()] {
            let ring = ring(&theme);
            assert_eq!(ring.len(), 1);
            assert_eq!(ring[0].color, theme.foreground.opacity(0.1));
            assert_eq!(ring[0].offset, point(px(0.), px(0.)));
            assert_eq!(ring[0].blur_radius, px(0.));
            assert_eq!(ring[0].spread_radius, px(1.));
        }
    }

    #[test]
    fn metrics_follow_size_and_spacing() {
        let theme = Theme::light();
        let default = CardMetrics {
            spacing: px(16.),
            title_text: theme.text_base,
            title_line_height: px(22.),
        };
        let small = CardMetrics {
            spacing: px(12.),
            title_text: theme.text_sm,
            title_line_height: px(19.25),
        };
        assert_eq!(metrics(CardSize::Default, None, &theme), default);
        assert_eq!(metrics(CardSize::Small, None, &theme), small);
        assert_eq!(
            metrics(CardSize::Small, Some(px(24.)), &theme),
            CardMetrics {
                spacing: px(24.),
                ..small
            }
        );
    }

    #[test]
    fn footer_is_detected() {
        assert!(!has_footer(&[]));
        assert!(!has_footer(&[
            CardHeader::new().into(),
            CardContent::new().into()
        ]));
        assert!(has_footer(&[
            CardHeader::new().into(),
            CardContent::new().into(),
            CardFooter::new().into(),
        ]));
    }
}
