//! shadcn `<Bubble>` and its parts: framed conversational content with optional reactions,
//! grouped in a `<BubbleGroup>`.

mod oklch;

use std::panic::Location;

use gpui::{
    AlignSelf, AnyElement, App, BoxShadow, ClickEvent, Div, ElementId, Hsla, Pixels, Stateful,
    StyleRefinement, Window, div, point, prelude::*, px, relative, transparent_black,
};

use crate::theme::{ActiveTheme, Theme, ThemeMode};

use oklch::{mix, tint};

/// Visual style of a [`Bubble`]: the colors of its content.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubbleVariant {
    #[default]
    Default,
    Secondary,
    Muted,
    Tinted,
    Outline,
    Ghost,
    Destructive,
}

/// Inline position: of a bubble in its column, or of the reactions on the bubble edge.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubbleAlign {
    #[default]
    Start,
    End,
}

/// The edge of the bubble that the reactions overlap.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubbleSide {
    Top,
    #[default]
    Bottom,
}

/// A child of a [`Bubble`].
pub enum BubbleChild {
    Content(BubbleContent),
    Reactions(BubbleReactions),
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A column of consecutive bubbles from the same sender, 8px apart.
#[derive(IntoElement, Default)]
pub struct BubbleGroup {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A message bubble: its content in the colors of its variant, and optional reactions on its
/// edge. It takes the width of its content, up to 80% of its column.
#[derive(IntoElement, Default)]
pub struct Bubble {
    variant: BubbleVariant,
    align: BubbleAlign,
    style: StyleRefinement,
    children: Vec<BubbleChild>,
}

/// The framed content of a [`Bubble`]. Its id defaults to the call site of
/// [`BubbleContent::new`]; set [`BubbleContent::id`] when creating clickable contents in a loop.
pub struct BubbleContent {
    id: ElementId,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A pill of reactions or quick actions that overlaps an edge of its [`Bubble`].
pub struct BubbleReactions {
    side: BubbleSide,
    align: BubbleAlign,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(BubbleGroup, Bubble, BubbleContent, BubbleReactions);
impl_parent_element!(BubbleGroup, BubbleContent, BubbleReactions);

impl From<BubbleContent> for BubbleChild {
    fn from(content: BubbleContent) -> Self {
        Self::Content(content)
    }
}

impl From<BubbleReactions> for BubbleChild {
    fn from(reactions: BubbleReactions) -> Self {
        Self::Reactions(reactions)
    }
}

impl Default for BubbleContent {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Default for BubbleReactions {
    fn default() -> Self {
        Self {
            side: BubbleSide::default(),
            align: BubbleAlign::End,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl BubbleGroup {
    /// Creates an empty group.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Bubble {
    /// Creates an empty default bubble at the start of its column.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the visual style.
    pub fn variant(mut self, variant: BubbleVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Puts the bubble at the start or the end of its column.
    pub fn align(mut self, align: BubbleAlign) -> Self {
        self.align = align;
        self
    }

    /// Adds a content or reactions.
    pub fn child(mut self, child: impl Into<BubbleChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds contents or reactions.
    pub fn children(mut self, children: impl IntoIterator<Item = impl Into<BubbleChild>>) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl BubbleContent {
    /// Creates an empty content identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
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

    /// Makes the content a button: a pointer, the hover colors of the variant, and the
    /// handler on click.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl BubbleReactions {
    /// Creates an empty row on the bottom edge, at the end of the bubble.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the edge of the bubble that the row overlaps.
    pub fn side(mut self, side: BubbleSide) -> Self {
        self.side = side;
        self
    }

    /// Puts the row 12px from the start or the end of the bubble.
    pub fn align(mut self, align: BubbleAlign) -> Self {
        self.align = align;
        self
    }
}

impl RenderOnce for BubbleGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().flex().flex_col().min_w_0().gap_2();
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for Bubble {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = colors(self.variant, theme);
        let mut root = frame(self.variant, self.align);
        root.style().refine(&self.style);
        root.children(parts(
            self.children,
            self.variant,
            self.align,
            &colors,
            theme,
        ))
    }
}

impl BubbleContent {
    /// The framed box of the content, in the colors of its variant, aligned like its bubble.
    fn render(
        self,
        variant: BubbleVariant,
        align: BubbleAlign,
        colors: &BubbleColors,
        theme: &Theme,
    ) -> Stateful<Div> {
        let content = framed(base(self.id, colors, theme), variant, theme);
        let mut content = interactive(aligned(content, align), self.on_click, colors);
        content.style().refine(&self.style);
        content.children(self.children)
    }
}

impl BubbleReactions {
    /// The muted pill with a ring in the card color, placed on the edge of the bubble.
    fn render(self, theme: &Theme) -> Div {
        let position = reactions_position(self.side, self.align);
        let mut reactions = div()
            .absolute()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap_1()
            .px_1p5()
            .py_0p5()
            .rounded_full()
            .bg(theme.muted)
            .text_size(theme.text_sm)
            .line_height(px(20.))
            .shadow(vec![ring(theme.card)])
            .when_some(position.top, |row, top| row.top(top))
            .when_some(position.bottom, |row, bottom| row.bottom(bottom))
            .when_some(position.left, |row, left| row.left(left))
            .when_some(position.right, |row, right| row.right(right));
        reactions.style().refine(&self.style);
        reactions.children(self.children)
    }
}

/// The column of a bubble: 4px between its contents, at most 80% of its column wide, or the
/// full width for the ghost variant.
fn frame(variant: BubbleVariant, align: BubbleAlign) -> Div {
    let root = div().relative().flex().flex_col().min_w_0().gap_1();
    let root = if variant == BubbleVariant::Ghost {
        root.max_w_full()
    } else {
        root.max_w(relative(0.8))
    };
    aligned(root, align)
}

/// The contents, then the reactions, so the reactions paint above the contents.
fn parts(
    children: Vec<BubbleChild>,
    variant: BubbleVariant,
    align: BubbleAlign,
    colors: &BubbleColors,
    theme: &Theme,
) -> Vec<AnyElement> {
    let (contents, reactions): (Vec<_>, Vec<_>) = children
        .into_iter()
        .partition(|child| matches!(child, BubbleChild::Content(_)));
    contents
        .into_iter()
        .chain(reactions)
        .map(|child| match child {
            BubbleChild::Content(content) => content
                .render(variant, align, colors, theme)
                .into_any_element(),
            BubbleChild::Reactions(reactions) => reactions.render(theme).into_any_element(),
        })
        .collect()
}

/// Puts an element at the start or the end of its flex column, at the width of its content.
fn aligned<E: Styled>(mut element: E, align: BubbleAlign) -> E {
    element.style().align_self = Some(match align {
        BubbleAlign::Start => AlignSelf::FlexStart,
        BubbleAlign::End => AlignSelf::FlexEnd,
    });
    element
}

/// The content box: 14px text on a 22.75px line, with the colors and the 1px border of the
/// variant.
fn base(id: ElementId, colors: &BubbleColors, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .min_w_0()
        .max_w_full()
        .overflow_hidden()
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .text_size(theme.text_sm)
        .line_height(px(22.75))
        .when_some(colors.foreground, |content, color| {
            content.text_color(color)
        })
}

/// The radius and padding of the content: none for the ghost variant.
fn framed(content: Stateful<Div>, variant: BubbleVariant, theme: &Theme) -> Stateful<Div> {
    if variant == BubbleVariant::Ghost {
        content.rounded(px(0.)).p_0()
    } else {
        content.rounded(theme.radius_xl).px_3().py_2()
    }
}

/// Adds the pointer, the hover colors and the click handler of a clickable content.
fn interactive(
    content: Stateful<Div>,
    on_click: Option<ClickHandler>,
    colors: &BubbleColors,
) -> Stateful<Div> {
    let background = colors.hover_background;
    let foreground = colors.hover_foreground;
    content.when_some(on_click, |content, handler| {
        content
            .cursor_pointer()
            .hover(move |style| {
                let style = style.bg(background);
                match foreground {
                    Some(color) => style.text_color(color),
                    None => style,
                }
            })
            .on_click(handler)
    })
}

/// The 3px ring around the reactions.
fn ring(color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(3.),
    }
}

/// Colors of a bubble variant. A foreground of `None` inherits the text color.
#[derive(Debug, PartialEq)]
struct BubbleColors {
    background: Hsla,
    foreground: Option<Hsla>,
    border: Hsla,
    hover_background: Hsla,
    hover_foreground: Option<Hsla>,
}

/// Returns the content colors of a variant, with the `dark:` values in dark mode.
fn colors(variant: BubbleVariant, theme: &Theme) -> BubbleColors {
    let dark = theme.mode() == ThemeMode::Dark;
    let pick = |light: f32, dark_value: f32| if dark { dark_value } else { light };
    let border = transparent_black();
    match variant {
        BubbleVariant::Default => BubbleColors {
            background: theme.primary,
            foreground: Some(theme.primary_foreground),
            border,
            hover_background: theme.primary.opacity(0.8),
            hover_foreground: None,
        },
        BubbleVariant::Secondary => BubbleColors {
            background: theme.secondary,
            foreground: Some(theme.secondary_foreground),
            border,
            hover_background: mix(theme.secondary, theme.foreground, 0.05),
            hover_foreground: None,
        },
        BubbleVariant::Muted => BubbleColors {
            background: theme.muted,
            foreground: None,
            border,
            hover_background: mix(theme.muted, theme.foreground, 0.05),
            hover_foreground: None,
        },
        BubbleVariant::Tinted => BubbleColors {
            background: tint(theme.primary, pick(0.93, 0.3), 0.4),
            foreground: Some(theme.foreground),
            border,
            hover_background: tint(theme.primary, pick(0.88, 0.35), 0.5),
            hover_foreground: None,
        },
        BubbleVariant::Outline => BubbleColors {
            background: theme.background,
            foreground: None,
            border: theme.border,
            hover_background: if dark {
                theme.input.opacity(0.3)
            } else {
                theme.muted
            },
            hover_foreground: Some(theme.foreground),
        },
        BubbleVariant::Ghost => BubbleColors {
            background: transparent_black(),
            foreground: None,
            border,
            hover_background: theme.muted.opacity(pick(1., 0.5)),
            hover_foreground: Some(theme.foreground),
        },
        BubbleVariant::Destructive => BubbleColors {
            background: theme.destructive.opacity(pick(0.1, 0.2)),
            foreground: Some(theme.destructive),
            border,
            hover_background: theme.destructive.opacity(pick(0.2, 0.3)),
            hover_foreground: None,
        },
    }
}

/// The offsets of the reactions from the edges of their bubble.
#[derive(Debug, PartialEq)]
struct ReactionsPosition {
    top: Option<Pixels>,
    bottom: Option<Pixels>,
    left: Option<Pixels>,
    right: Option<Pixels>,
}

/// Places the reactions 18px outside the top or bottom edge, 75% of a 24px row, and 12px
/// from the start or the end.
fn reactions_position(side: BubbleSide, align: BubbleAlign) -> ReactionsPosition {
    let outside = px(-18.);
    let inset = px(12.);
    ReactionsPosition {
        top: (side == BubbleSide::Top).then_some(outside),
        bottom: (side == BubbleSide::Bottom).then_some(outside),
        left: (align == BubbleAlign::Start).then_some(inset),
        right: (align == BubbleAlign::End).then_some(inset),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let bubble = Bubble::default();
        assert_eq!(bubble.variant, BubbleVariant::Default);
        assert_eq!(bubble.align, BubbleAlign::Start);
        assert!(bubble.children.is_empty());
        let content = BubbleContent::default();
        assert!(content.on_click.is_none());
        assert!(content.children.is_empty());
        let reactions = BubbleReactions::default();
        assert_eq!(reactions.side, BubbleSide::Bottom);
        assert_eq!(reactions.align, BubbleAlign::End);
        assert!(reactions.children.is_empty());
        assert!(BubbleGroup::default().children.is_empty());
    }

    #[test]
    fn setters_store_values() {
        let bubble = Bubble::new()
            .variant(BubbleVariant::Tinted)
            .align(BubbleAlign::End)
            .child(BubbleReactions::new())
            .children([BubbleContent::new().id("answer")]);
        assert_eq!(bubble.variant, BubbleVariant::Tinted);
        assert_eq!(bubble.align, BubbleAlign::End);
        assert!(matches!(bubble.children[0], BubbleChild::Reactions(_)));
        assert!(matches!(
            &bubble.children[1],
            BubbleChild::Content(content) if content.id == ElementId::Name("answer".into())
        ));

        let content = BubbleContent::new().on_click(|_, _, _| {}).child("Hi");
        assert!(content.on_click.is_some());
        assert_eq!(content.children.len(), 1);

        let reactions = BubbleReactions::new()
            .side(BubbleSide::Top)
            .align(BubbleAlign::Start)
            .child("👍");
        assert_eq!(reactions.side, BubbleSide::Top);
        assert_eq!(reactions.align, BubbleAlign::Start);
        assert_eq!(reactions.children.len(), 1);

        let group = BubbleGroup::new().child(Bubble::new()).child(Bubble::new());
        assert_eq!(group.children.len(), 2);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = BubbleContent::new();
        let second = BubbleContent::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn variant_colors_use_theme_tokens() {
        let theme = Theme::light();
        let clear = transparent_black();
        let cases = [
            (
                BubbleVariant::Default,
                theme.primary,
                Some(theme.primary_foreground),
                clear,
                theme.primary.opacity(0.8),
                None,
            ),
            (
                BubbleVariant::Secondary,
                theme.secondary,
                Some(theme.secondary_foreground),
                clear,
                mix(theme.secondary, theme.foreground, 0.05),
                None,
            ),
            (
                BubbleVariant::Muted,
                theme.muted,
                None,
                clear,
                mix(theme.muted, theme.foreground, 0.05),
                None,
            ),
            (
                BubbleVariant::Tinted,
                tint(theme.primary, 0.93, 0.4),
                Some(theme.foreground),
                clear,
                tint(theme.primary, 0.88, 0.5),
                None,
            ),
            (
                BubbleVariant::Outline,
                theme.background,
                None,
                theme.border,
                theme.muted,
                Some(theme.foreground),
            ),
            (
                BubbleVariant::Ghost,
                clear,
                None,
                clear,
                theme.muted,
                Some(theme.foreground),
            ),
            (
                BubbleVariant::Destructive,
                theme.destructive.opacity(0.1),
                Some(theme.destructive),
                clear,
                theme.destructive.opacity(0.2),
                None,
            ),
        ];
        for (variant, background, foreground, border, hover_background, hover_foreground) in cases {
            assert_eq!(
                colors(variant, &theme),
                BubbleColors {
                    background,
                    foreground,
                    border,
                    hover_background,
                    hover_foreground,
                },
                "{variant:?}"
            );
        }
    }

    #[test]
    fn dark_variant_colors_use_dark_values() {
        let theme = Theme::dark();
        let clear = transparent_black();
        let cases = [
            (
                BubbleVariant::Default,
                theme.primary,
                Some(theme.primary_foreground),
                clear,
                theme.primary.opacity(0.8),
                None,
            ),
            (
                BubbleVariant::Secondary,
                theme.secondary,
                Some(theme.secondary_foreground),
                clear,
                mix(theme.secondary, theme.foreground, 0.05),
                None,
            ),
            (
                BubbleVariant::Muted,
                theme.muted,
                None,
                clear,
                mix(theme.muted, theme.foreground, 0.05),
                None,
            ),
            (
                BubbleVariant::Tinted,
                tint(theme.primary, 0.3, 0.4),
                Some(theme.foreground),
                clear,
                tint(theme.primary, 0.35, 0.5),
                None,
            ),
            (
                BubbleVariant::Outline,
                theme.background,
                None,
                theme.border,
                theme.input.opacity(0.3),
                Some(theme.foreground),
            ),
            (
                BubbleVariant::Ghost,
                clear,
                None,
                clear,
                theme.muted.opacity(0.5),
                Some(theme.foreground),
            ),
            (
                BubbleVariant::Destructive,
                theme.destructive.opacity(0.2),
                Some(theme.destructive),
                clear,
                theme.destructive.opacity(0.3),
                None,
            ),
        ];
        for (variant, background, foreground, border, hover_background, hover_foreground) in cases {
            assert_eq!(
                colors(variant, &theme),
                BubbleColors {
                    background,
                    foreground,
                    border,
                    hover_background,
                    hover_foreground,
                },
                "{variant:?}"
            );
        }
    }

    #[test]
    fn reactions_position_follows_side_and_align() {
        let outside = Some(px(-18.));
        let inset = Some(px(12.));
        let cases = [
            (
                BubbleSide::Bottom,
                BubbleAlign::End,
                None,
                outside,
                None,
                inset,
            ),
            (
                BubbleSide::Bottom,
                BubbleAlign::Start,
                None,
                outside,
                inset,
                None,
            ),
            (
                BubbleSide::Top,
                BubbleAlign::End,
                outside,
                None,
                None,
                inset,
            ),
            (
                BubbleSide::Top,
                BubbleAlign::Start,
                outside,
                None,
                inset,
                None,
            ),
        ];
        for (side, align, top, bottom, left, right) in cases {
            assert_eq!(
                reactions_position(side, align),
                ReactionsPosition {
                    top,
                    bottom,
                    left,
                    right,
                },
                "{side:?} {align:?}"
            );
        }
    }
}
