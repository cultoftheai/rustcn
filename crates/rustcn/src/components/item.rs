//! shadcn `<Item>` and its parts: a row of media, content and actions, with optional header
//! and footer rows, grouped in an `<ItemGroup>`.

use std::panic::Location;

use gpui::{
    AlignSelf, AnyElement, App, ClickEvent, Div, ElementId, FontWeight, Hsla, Pixels, Stateful,
    StyleRefinement, Window, div, prelude::*, px, transparent_black,
};

use crate::{
    components::separator::Separator,
    theme::{ActiveTheme, Theme},
};

/// Visual style of an [`Item`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemVariant {
    #[default]
    Default,
    Outline,
    Muted,
}

/// Padding, gaps, image media and description text of an [`Item`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemSize {
    #[default]
    Default,
    Small,
    ExtraSmall,
}

/// How an [`ItemMedia`] shows its children: as they are, as an icon, or as an image cropped to a
/// square that follows the size of the item.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemMediaVariant {
    #[default]
    Default,
    Icon,
    Image,
}

/// A child of an [`Item`].
pub enum ItemChild {
    Header(ItemHeader),
    Media(ItemMedia),
    Content(ItemContent),
    Actions(ItemActions),
    Footer(ItemFooter),
}

/// A child of an [`ItemContent`].
pub enum ItemContentChild {
    Title(ItemTitle),
    Description(ItemDescription),
}

/// A child of an [`ItemGroup`].
pub enum ItemGroupChild {
    Item(Item),
    Separator(ItemSeparator),
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A flex container for a media, a title with a description and actions. Its id defaults to
/// the call site of [`Item::new`]; set [`Item::id`] when creating clickable items in a loop.
#[derive(IntoElement)]
pub struct Item {
    id: ElementId,
    variant: ItemVariant,
    size: ItemSize,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<ItemChild>,
}

/// A full width column of items, with an optional [`ItemSeparator`] between them.
#[derive(IntoElement, Default)]
pub struct ItemGroup {
    style: StyleRefinement,
    children: Vec<ItemGroupChild>,
}

/// A horizontal line between two items of an [`ItemGroup`].
#[derive(Default)]
pub struct ItemSeparator {
    style: StyleRefinement,
}

/// The icon, avatar or image of an [`Item`], at the start of its row.
#[derive(Default)]
pub struct ItemMedia {
    variant: ItemMediaVariant,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The column of an [`Item`] that holds its title and description.
#[derive(Default)]
pub struct ItemContent {
    style: StyleRefinement,
    children: Vec<ItemContentChild>,
}

/// The title of an [`Item`], cut to one line.
#[derive(Default)]
pub struct ItemTitle {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The muted description of an [`Item`], cut to two lines and clipped to its box. Pass a
/// [`ClampedText`](crate::ClampedText) child to end a cut text with an ellipsis.
#[derive(Default)]
pub struct ItemDescription {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The buttons or icons at the end of the row of an [`Item`].
#[derive(Default)]
pub struct ItemActions {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A full row above the media, content and actions of an [`Item`].
#[derive(Default)]
pub struct ItemHeader {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A full row below the media, content and actions of an [`Item`].
#[derive(Default)]
pub struct ItemFooter {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(
    Item,
    ItemGroup,
    ItemSeparator,
    ItemMedia,
    ItemContent,
    ItemTitle,
    ItemDescription,
    ItemActions,
    ItemHeader,
    ItemFooter,
);
impl_parent_element!(
    ItemMedia,
    ItemTitle,
    ItemDescription,
    ItemActions,
    ItemHeader,
    ItemFooter,
);

impl From<ItemHeader> for ItemChild {
    fn from(header: ItemHeader) -> Self {
        Self::Header(header)
    }
}

impl From<ItemMedia> for ItemChild {
    fn from(media: ItemMedia) -> Self {
        Self::Media(media)
    }
}

impl From<ItemContent> for ItemChild {
    fn from(content: ItemContent) -> Self {
        Self::Content(content)
    }
}

impl From<ItemActions> for ItemChild {
    fn from(actions: ItemActions) -> Self {
        Self::Actions(actions)
    }
}

impl From<ItemFooter> for ItemChild {
    fn from(footer: ItemFooter) -> Self {
        Self::Footer(footer)
    }
}

impl From<ItemTitle> for ItemContentChild {
    fn from(title: ItemTitle) -> Self {
        Self::Title(title)
    }
}

impl From<ItemDescription> for ItemContentChild {
    fn from(description: ItemDescription) -> Self {
        Self::Description(description)
    }
}

impl From<Item> for ItemGroupChild {
    fn from(item: Item) -> Self {
        Self::Item(item)
    }
}

impl From<ItemSeparator> for ItemGroupChild {
    fn from(separator: ItemSeparator) -> Self {
        Self::Separator(separator)
    }
}

impl Default for Item {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Item {
    /// Creates an empty default item identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            variant: ItemVariant::default(),
            size: ItemSize::default(),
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
    pub fn variant(mut self, variant: ItemVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: ItemSize) -> Self {
        self.size = size;
        self
    }

    /// Makes the item clickable, like a link: a pointer, the muted background on hover, and
    /// the handler on click.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    /// Adds a header, media, content, actions or footer.
    pub fn child(mut self, child: impl Into<ItemChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds headers, media, contents, actions or footers.
    pub fn children(mut self, children: impl IntoIterator<Item = impl Into<ItemChild>>) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl ItemGroup {
    /// Creates an empty group.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an item or a separator.
    pub fn child(mut self, child: impl Into<ItemGroupChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds items or separators.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<ItemGroupChild>>,
    ) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl ItemSeparator {
    /// Creates a separator.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ItemMedia {
    /// Creates an empty media of the default variant.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets how the media shows its children.
    pub fn variant(mut self, variant: ItemMediaVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl ItemContent {
    /// Creates an empty content.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a title or a description.
    pub fn child(mut self, child: impl Into<ItemContentChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds titles or descriptions.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<ItemContentChild>>,
    ) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl ItemTitle {
    /// Creates an empty title.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ItemDescription {
    /// Creates an empty description.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ItemActions {
    /// Creates an empty actions row.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ItemHeader {
    /// Creates an empty header.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ItemFooter {
    /// Creates an empty footer.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for Item {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let metrics = metrics(self.size, theme);
        let has_description = has_description(&self.children);
        let frame = frame(self.id, &colors(self.variant, theme), &metrics, theme);
        let mut root = interactive(frame, self.on_click, theme);
        root.style().refine(&self.style);
        root.children(rows(self.children, &metrics, has_description, theme))
    }
}

impl RenderOnce for ItemGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div()
            .flex()
            .flex_col()
            .w_full()
            .gap(group_gap(&self.children));
        root.style().refine(&self.style);
        root.children(self.children.into_iter().map(|child| match child {
            ItemGroupChild::Item(item) => item.into_any_element(),
            ItemGroupChild::Separator(separator) => separator.render().into_any_element(),
        }))
    }
}

impl ItemChild {
    /// Renders the child with the size of its item. `fills` tells a content whether it grows.
    fn render(
        self,
        fills: bool,
        metrics: &ItemMetrics,
        has_description: bool,
        theme: &Theme,
    ) -> AnyElement {
        match self {
            Self::Header(header) => header.render().into_any_element(),
            Self::Media(media) => media
                .render(metrics, has_description, theme)
                .into_any_element(),
            Self::Content(content) => content.render(fills, metrics, theme).into_any_element(),
            Self::Actions(actions) => actions.render().into_any_element(),
            Self::Footer(footer) => footer.render().into_any_element(),
        }
    }
}

impl ItemSeparator {
    /// A horizontal [`Separator`] with 8px above and below.
    fn render(self) -> Separator {
        let mut separator = Separator::new().my_2();
        separator.style().refine(&self.style);
        separator
    }
}

impl ItemMedia {
    /// The media box: at the top of the row, 2px lower, when the item has a description, and a
    /// rounded square of the image size for the image variant.
    fn render(self, metrics: &ItemMetrics, has_description: bool, theme: &Theme) -> Div {
        let mut media = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap_2()
            .when(has_description, top_aligned)
            .when(self.variant == ItemMediaVariant::Image, |media| {
                media
                    .size(metrics.image)
                    .overflow_hidden()
                    .rounded(theme.radius_sm)
            });
        media.style().refine(&self.style);
        media.children(self.children)
    }
}

impl ItemContent {
    /// The column of titles and descriptions. It grows to fill the row unless `fills` is false.
    fn render(self, fills: bool, metrics: &ItemMetrics, theme: &Theme) -> Div {
        let column = div().flex().flex_col().gap(metrics.content_gap);
        let mut column = if fills {
            column.flex_1().min_w_0()
        } else {
            column.flex_none()
        };
        column.style().refine(&self.style);
        column.children(self.children.into_iter().map(|child| match child {
            ItemContentChild::Title(title) => title.render(theme),
            ItemContentChild::Description(description) => description.render(metrics, theme),
        }))
    }
}

impl ItemTitle {
    /// Medium text on one line, its children in a row.
    fn render(self, theme: &Theme) -> Div {
        let mut title = div()
            .flex()
            .items_center()
            .gap_2()
            .min_w_0()
            .text_size(theme.text_sm)
            .line_height(px(19.25))
            .font_weight(FontWeight::MEDIUM)
            .line_clamp(1);
        title.style().refine(&self.style);
        title.children(self.children)
    }
}

impl ItemDescription {
    /// Muted text on at most two lines, in the text size of the item.
    fn render(self, metrics: &ItemMetrics, theme: &Theme) -> Div {
        let mut description = div()
            .text_size(metrics.description_text)
            .line_height(metrics.description_line_height)
            .font_weight(FontWeight::NORMAL)
            .text_color(theme.muted_foreground)
            .line_clamp(2)
            .overflow_hidden();
        description.style().refine(&self.style);
        description.children(self.children)
    }
}

impl ItemActions {
    /// A row of the actions with an 8px gap.
    fn render(self) -> Div {
        let mut actions = div().flex().items_center().gap_2();
        actions.style().refine(&self.style);
        actions.children(self.children)
    }
}

impl ItemHeader {
    /// A full width row that spreads its children.
    fn render(self) -> Div {
        let mut header = full_row();
        header.style().refine(&self.style);
        header.children(self.children)
    }
}

impl ItemFooter {
    /// A full width row that spreads its children.
    fn render(self) -> Div {
        let mut footer = full_row();
        footer.style().refine(&self.style);
        footer.children(self.children)
    }
}

/// Moves a media to the top of the row and 2px lower, beside the first line of the title.
fn top_aligned(media: Div) -> Div {
    let mut media = media.relative().top(px(2.));
    media.style().align_self = Some(AlignSelf::FlexStart);
    media
}

/// The row of a header or a footer.
fn full_row() -> Div {
    div()
        .flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_2()
}

/// The box of an item: a column of its rows, with the border, background and padding of its
/// variant and size.
fn frame(
    id: ElementId,
    colors: &ItemColors,
    metrics: &ItemMetrics,
    theme: &Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_col()
        .w_full()
        .gap(metrics.gap)
        .px(metrics.padding_x)
        .py(metrics.padding_y)
        .rounded(theme.radius_lg)
        .border_1()
        .border_color(colors.border)
        .text_size(theme.text_sm)
        .when_some(colors.background, |frame, background| frame.bg(background))
}

/// Adds the pointer, the hover background and the click handler of a clickable item.
fn interactive(
    frame: Stateful<Div>,
    on_click: Option<ClickHandler>,
    theme: &Theme,
) -> Stateful<Div> {
    let hover = hover_background(on_click.is_some(), theme);
    frame
        .when_some(hover, |frame, background| {
            frame
                .cursor_pointer()
                .hover(move |style| style.bg(background))
        })
        .when_some(on_click, |frame, handler| frame.on_click(handler))
}

/// The headers, then one row with the media, contents and actions, then the footers.
fn rows(
    children: Vec<ItemChild>,
    metrics: &ItemMetrics,
    has_description: bool,
    theme: &Theme,
) -> Vec<AnyElement> {
    let mut headers = Vec::new();
    let mut row = Vec::new();
    let mut footers = Vec::new();
    for child in children {
        match child {
            ItemChild::Header(_) => headers.push(child),
            ItemChild::Footer(_) => footers.push(child),
            _ => row.push(child),
        }
    }
    let render = |child: ItemChild| child.render(true, metrics, has_description, theme);
    headers
        .into_iter()
        .map(render)
        .chain(main_row(row, metrics, has_description, theme))
        .chain(footers.into_iter().map(render))
        .collect()
}

/// The row of the media, contents and actions in the order they were added, or nothing
/// when there are none.
fn main_row(
    children: Vec<ItemChild>,
    metrics: &ItemMetrics,
    has_description: bool,
    theme: &Theme,
) -> Option<AnyElement> {
    if children.is_empty() {
        return None;
    }
    let fills: Vec<bool> = (0..children.len())
        .map(|ix| content_fills(ix.checked_sub(1).map(|previous| &children[previous])))
        .collect();
    let row = div().flex().w_full().items_center().gap(metrics.gap);
    Some(
        row.children(
            children
                .into_iter()
                .zip(fills)
                .map(|(child, fills)| child.render(fills, metrics, has_description, theme)),
        )
        .into_any_element(),
    )
}

/// Colors of an item variant.
#[derive(Debug, PartialEq)]
struct ItemColors {
    background: Option<Hsla>,
    border: Hsla,
}

/// Returns the background and border colors of a variant.
fn colors(variant: ItemVariant, theme: &Theme) -> ItemColors {
    match variant {
        ItemVariant::Default => ItemColors {
            background: None,
            border: transparent_black(),
        },
        ItemVariant::Outline => ItemColors {
            background: None,
            border: theme.border,
        },
        ItemVariant::Muted => ItemColors {
            background: Some(theme.muted.opacity(0.5)),
            border: transparent_black(),
        },
    }
}

/// Dimensions of an item size.
#[derive(Debug, PartialEq)]
struct ItemMetrics {
    gap: Pixels,
    padding_x: Pixels,
    padding_y: Pixels,
    image: Pixels,
    content_gap: Pixels,
    description_text: Pixels,
    description_line_height: Pixels,
}

/// The nova dimensions of each size.
fn metrics(size: ItemSize, theme: &Theme) -> ItemMetrics {
    let regular = |image: Pixels| ItemMetrics {
        gap: px(10.),
        padding_x: px(12.),
        padding_y: px(10.),
        image,
        content_gap: px(4.),
        description_text: theme.text_sm,
        description_line_height: px(21.),
    };
    match size {
        ItemSize::Default => regular(px(40.)),
        ItemSize::Small => regular(px(32.)),
        ItemSize::ExtraSmall => ItemMetrics {
            gap: px(8.),
            padding_x: px(10.),
            padding_y: px(8.),
            image: px(24.),
            content_gap: px(0.),
            description_text: theme.text_xs,
            description_line_height: px(18.),
        },
    }
}

/// The background of a hovered item: the muted color when it is clickable, else none.
fn hover_background(clickable: bool, theme: &Theme) -> Option<Hsla> {
    clickable.then_some(theme.muted)
}

/// Whether any content of the item holds a description, which moves the media to the top.
fn has_description(children: &[ItemChild]) -> bool {
    children.iter().any(|child| match child {
        ItemChild::Content(content) => content
            .children
            .iter()
            .any(|child| matches!(child, ItemContentChild::Description(_))),
        _ => false,
    })
}

/// Whether a content grows to fill the row: not when it follows another content.
fn content_fills(previous: Option<&ItemChild>) -> bool {
    !matches!(previous, Some(ItemChild::Content(_)))
}

/// The gap between the items of a group: 8px if any item is extra small, else 10px if any
/// item is small, else 16px.
fn group_gap(children: &[ItemGroupChild]) -> Pixels {
    let has = |size: ItemSize| {
        children
            .iter()
            .any(|child| matches!(child, ItemGroupChild::Item(item) if item.size == size))
    };
    if has(ItemSize::ExtraSmall) {
        px(8.)
    } else if has(ItemSize::Small) {
        px(10.)
    } else {
        px(16.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let item = Item::new();
        assert_eq!(item.variant, ItemVariant::Default);
        assert_eq!(item.size, ItemSize::Default);
        assert!(item.on_click.is_none());
        assert!(item.children.is_empty());
        assert_eq!(Item::default().variant, ItemVariant::Default);
        assert_eq!(ItemMedia::new().variant, ItemMediaVariant::Default);
        assert!(ItemGroup::new().children.is_empty());
        assert!(ItemContent::new().children.is_empty());
        assert!(ItemTitle::new().children.is_empty());
        assert!(ItemDescription::new().children.is_empty());
        assert!(ItemActions::new().children.is_empty());
        assert!(ItemHeader::new().children.is_empty());
        assert!(ItemFooter::new().children.is_empty());
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = Item::new();
        let second = Item::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn setters_store_values() {
        let item = Item::new()
            .id("profile")
            .variant(ItemVariant::Outline)
            .size(ItemSize::Small)
            .on_click(|_, _, _| {})
            .child(ItemHeader::new().child("Header"))
            .child(ItemMedia::new().variant(ItemMediaVariant::Icon).child("i"))
            .child(
                ItemContent::new()
                    .child(ItemTitle::new().child("Title"))
                    .children([ItemDescription::new().child("Description")]),
            )
            .child(ItemActions::new().child("Action"))
            .children([ItemFooter::new().child("Footer")]);
        assert_eq!(item.id, ElementId::Name("profile".into()));
        assert_eq!(item.variant, ItemVariant::Outline);
        assert_eq!(item.size, ItemSize::Small);
        assert!(item.on_click.is_some());
        assert_eq!(item.children.len(), 5);
        let ItemChild::Media(media) = &item.children[1] else {
            panic!("the second child is not a media");
        };
        assert_eq!(media.variant, ItemMediaVariant::Icon);
        assert_eq!(media.children.len(), 1);
        let ItemChild::Content(content) = &item.children[2] else {
            panic!("the third child is not a content");
        };
        assert_eq!(content.children.len(), 2);
        assert!(matches!(item.children[0], ItemChild::Header(_)));
        assert!(matches!(item.children[3], ItemChild::Actions(_)));
        assert!(matches!(item.children[4], ItemChild::Footer(_)));

        let group = ItemGroup::new()
            .child(Item::new())
            .child(ItemSeparator::new())
            .children([Item::new()]);
        assert_eq!(group.children.len(), 3);
        assert!(matches!(group.children[1], ItemGroupChild::Separator(_)));
    }

    #[test]
    fn variant_colors_use_theme_tokens() {
        let theme = Theme::light();
        let cases = [
            (ItemVariant::Default, None, transparent_black()),
            (ItemVariant::Outline, None, theme.border),
            (
                ItemVariant::Muted,
                Some(theme.muted.opacity(0.5)),
                transparent_black(),
            ),
        ];
        for (variant, background, border) in cases {
            assert_eq!(
                colors(variant, &theme),
                ItemColors { background, border },
                "{variant:?}"
            );
        }
    }

    #[test]
    fn size_metrics_follow_nova() {
        let theme = Theme::light();
        let regular = |image: Pixels| ItemMetrics {
            gap: px(10.),
            padding_x: px(12.),
            padding_y: px(10.),
            image,
            content_gap: px(4.),
            description_text: theme.text_sm,
            description_line_height: px(21.),
        };
        let cases = [
            (ItemSize::Default, regular(px(40.))),
            (ItemSize::Small, regular(px(32.))),
            (
                ItemSize::ExtraSmall,
                ItemMetrics {
                    gap: px(8.),
                    padding_x: px(10.),
                    padding_y: px(8.),
                    image: px(24.),
                    content_gap: px(0.),
                    description_text: theme.text_xs,
                    description_line_height: px(18.),
                },
            ),
        ];
        for (size, expected) in cases {
            assert_eq!(metrics(size, &theme), expected, "{size:?}");
        }
    }

    #[test]
    fn media_moves_to_top_when_item_has_description() {
        assert!(!has_description(&[]));
        assert!(!has_description(&[ItemMedia::new().into()]));
        assert!(!has_description(&[ItemContent::new()
            .child(ItemTitle::new())
            .into()]));
        assert!(has_description(&[
            ItemMedia::new().into(),
            ItemContent::new().child(ItemTitle::new()).into(),
            ItemContent::new().child(ItemDescription::new()).into(),
        ]));
    }

    #[test]
    fn content_after_content_keeps_its_width() {
        assert!(content_fills(None));
        assert!(content_fills(Some(&ItemMedia::new().into())));
        assert!(content_fills(Some(&ItemActions::new().into())));
        assert!(!content_fills(Some(&ItemContent::new().into())));
    }

    #[test]
    fn hover_background_only_when_clickable() {
        for theme in [Theme::light(), Theme::dark()] {
            assert_eq!(hover_background(false, &theme), None);
            assert_eq!(hover_background(true, &theme), Some(theme.muted));
        }
    }

    #[test]
    fn group_gap_follows_the_smallest_item() {
        let group = |sizes: &[ItemSize]| {
            sizes
                .iter()
                .map(|size| Item::new().size(*size).into())
                .collect::<Vec<ItemGroupChild>>()
        };
        assert_eq!(group_gap(&[]), px(16.));
        assert_eq!(group_gap(&group(&[ItemSize::Default])), px(16.));
        assert_eq!(
            group_gap(&group(&[ItemSize::Default, ItemSize::Small])),
            px(10.)
        );
        assert_eq!(
            group_gap(&group(&[ItemSize::Small, ItemSize::ExtraSmall])),
            px(8.)
        );
    }
}
