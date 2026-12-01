//! shadcn `<Avatar>`.

use gpui::{
    AnyElement, App, BoxShadow, Div, ImageSource, Img, ObjectFit, Pixels, SharedString,
    StyleRefinement, Window, div, img, point, prelude::*, px,
};

use crate::{
    icon::{Icon, IconName},
    theme::{ActiveTheme, Theme},
};

/// Size of an [`Avatar`]: 24px, 32px or 40px.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvatarSize {
    Small,
    #[default]
    Default,
    Large,
}

/// A round image that represents a user, with a text fallback and an optional badge.
#[derive(IntoElement, Default)]
pub struct Avatar {
    size: AvatarSize,
    image: Option<ImageSource>,
    fallback: Option<SharedString>,
    grayscale: bool,
    badge: Option<AvatarBadge>,
    style: StyleRefinement,
}

/// A dot at the bottom right corner of an [`Avatar`], with an optional icon.
#[derive(Default)]
pub struct AvatarBadge {
    icon: Option<IconName>,
    style: StyleRefinement,
}

/// A row of overlapping [`Avatar`]s, with an optional [`AvatarGroupCount`] at the end.
#[derive(IntoElement, Default)]
pub struct AvatarGroup {
    grayscale: bool,
    avatars: Vec<Avatar>,
    count: Option<AvatarGroupCount>,
    style: StyleRefinement,
}

/// The muted circle after the avatars of an [`AvatarGroup`], such as `+3`.
#[derive(Default)]
pub struct AvatarGroupCount {
    icon: Option<IconName>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Avatar, AvatarBadge, AvatarGroup, AvatarGroupCount);
impl_parent_element!(AvatarGroupCount);

impl Avatar {
    /// Creates a default sized avatar without image, fallback or badge.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the size.
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the image, cropped to fill the circle. A local asset path such as
    /// `"images/shadcn.jpg"` or anything else that [`gpui::img`] takes.
    pub fn image(mut self, source: impl Into<ImageSource>) -> Self {
        self.image = Some(source.into());
        self
    }

    /// Sets the text shown when there is no image or the image fails to load.
    pub fn fallback(mut self, text: impl Into<SharedString>) -> Self {
        self.fallback = Some(text.into());
        self
    }

    /// Draws the image in grayscale.
    pub fn grayscale(mut self, grayscale: bool) -> Self {
        self.grayscale = grayscale;
        self
    }

    /// Sets the badge, shown at the bottom right corner.
    pub fn badge(mut self, badge: AvatarBadge) -> Self {
        self.badge = Some(badge);
        self
    }
}

impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let metrics = metrics(self.size, theme);
        let mut root = div()
            .relative()
            .flex()
            .flex_none()
            .size(metrics.size)
            .rounded_full();
        root.style().refine(&self.style);
        root.children(content(
            self.image,
            self.fallback,
            self.grayscale,
            metrics,
            theme,
        ))
        .children(self.badge.map(|badge| badge.render(&metrics, theme)))
    }
}

impl AvatarBadge {
    /// Creates a badge without icon.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows an 8px icon in the badge. A small avatar hides it.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    fn render(self, metrics: &AvatarMetrics, theme: &Theme) -> Div {
        let mut badge = div()
            .absolute()
            .right_0()
            .bottom_0()
            .flex()
            .items_center()
            .justify_center()
            .size(metrics.badge)
            .rounded_full()
            .bg(theme.primary)
            .text_color(theme.primary_foreground)
            .shadow(ring(theme));
        badge.style().refine(&self.style);
        badge.children(
            self.icon
                .zip(metrics.badge_icon)
                .map(|(icon, size)| Icon::new(icon).size(size)),
        )
    }
}

impl AvatarGroup {
    /// Creates an empty group.
    pub fn new() -> Self {
        Self::default()
    }

    /// Draws the images of every avatar of the group in grayscale.
    pub fn grayscale(mut self, grayscale: bool) -> Self {
        self.grayscale = grayscale;
        self
    }

    /// Adds an avatar.
    pub fn child(mut self, avatar: Avatar) -> Self {
        self.avatars.push(avatar);
        self
    }

    /// Adds avatars.
    pub fn children(mut self, avatars: impl IntoIterator<Item = Avatar>) -> Self {
        self.avatars.extend(avatars);
        self
    }

    /// Sets the count, shown after the avatars.
    pub fn count(mut self, count: AvatarGroupCount) -> Self {
        self.count = Some(count);
        self
    }
}

impl RenderOnce for AvatarGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let metrics = metrics(count_size(&self.avatars), theme);
        let width = group_width(&self.avatars, self.count.is_some(), &metrics, theme);
        let mut root = div().flex().min_w(width);
        root.style().refine(&self.style);
        let last = self.avatars.len() + usize::from(self.count.is_some());
        let grayscale = self.grayscale;
        let avatars = self.avatars.into_iter().enumerate().map(|(ix, avatar)| {
            grouped(avatar, grayscale, ix + 1 == last, theme).into_any_element()
        });
        root.children(avatars).children(
            self.count
                .map(|count| count.render(&metrics, theme).into_any_element()),
        )
    }
}

impl AvatarGroupCount {
    /// Creates an empty count.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows an icon before the children, sized like the avatars of the group.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    fn render(self, metrics: &AvatarMetrics, theme: &Theme) -> Div {
        let mut count = div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(metrics.size)
            .rounded_full()
            .bg(theme.muted)
            .text_color(theme.muted_foreground)
            .text_size(theme.text_sm)
            .shadow(ring(theme));
        count.style().refine(&self.style);
        count
            .children(
                self.icon
                    .map(|icon| Icon::new(icon).size(metrics.count_icon)),
            )
            .children(self.children)
    }
}

/// The sizes that follow the size of an avatar.
#[derive(Clone, Copy, Debug, PartialEq)]
struct AvatarMetrics {
    size: Pixels,
    fallback_text: Pixels,
    badge: Pixels,
    badge_icon: Option<Pixels>,
    count_icon: Pixels,
}

/// The sizes of the nova style for an avatar size.
fn metrics(size: AvatarSize, theme: &Theme) -> AvatarMetrics {
    match size {
        AvatarSize::Small => AvatarMetrics {
            size: px(24.),
            fallback_text: theme.text_xs,
            badge: px(8.),
            badge_icon: None,
            count_icon: px(12.),
        },
        AvatarSize::Default => AvatarMetrics {
            size: px(32.),
            fallback_text: theme.text_sm,
            badge: px(10.),
            badge_icon: Some(px(8.)),
            count_icon: px(16.),
        },
        AvatarSize::Large => AvatarMetrics {
            size: px(40.),
            fallback_text: theme.text_sm,
            badge: px(12.),
            badge_icon: Some(px(8.)),
            count_icon: px(20.),
        },
    }
}

/// The size of the count of a group: `Large` if any avatar is large, else `Small` if any is
/// small, else `Default`.
fn count_size(avatars: &[Avatar]) -> AvatarSize {
    let has = |size: AvatarSize| avatars.iter().any(|avatar| avatar.size == size);
    if has(AvatarSize::Large) {
        AvatarSize::Large
    } else if has(AvatarSize::Small) {
        AvatarSize::Small
    } else {
        AvatarSize::Default
    }
}

/// The width of the overlapping row: every avatar and the count, minus 8px per overlap. The
/// group sets it as its minimum width, because GPUI measures a row with negative margins 0px
/// wide inside another flex row.
fn group_width(
    avatars: &[Avatar],
    has_count: bool,
    count_metrics: &AvatarMetrics,
    theme: &Theme,
) -> Pixels {
    let count = has_count.then_some(count_metrics.size);
    let sizes = avatars
        .iter()
        .map(|avatar| metrics(avatar.size, theme).size)
        .chain(count);
    let items = avatars.len() + usize::from(has_count);
    let overlaps = px(8.) * items.saturating_sub(1) as f32;
    sizes.fold(px(0.), |width, size| width + size) - overlaps
}

/// `ring-2 ring-background`: a 2px ring in the background color.
fn ring(theme: &Theme) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: theme.background,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(2.),
    }]
}

/// An avatar as an item of a group: ringed, grayscale with the group, and overlapping the next
/// item by 8px unless it is the last.
fn grouped(avatar: Avatar, grayscale: bool, last: bool, theme: &Theme) -> Avatar {
    let grayscale = avatar.grayscale || grayscale;
    avatar
        .grayscale(grayscale)
        .shadow(ring(theme))
        .when(!last, |avatar| avatar.mr(px(-8.)))
}

/// The image with the fallback behind it, the fallback alone, or nothing.
fn content(
    source: Option<ImageSource>,
    text: Option<SharedString>,
    grayscale: bool,
    metrics: AvatarMetrics,
    theme: &Theme,
) -> Option<AnyElement> {
    match (source, text) {
        (Some(source), text) => {
            Some(image(source, text, grayscale, metrics, theme).into_any_element())
        }
        (None, Some(text)) => Some(fallback(text, &metrics, theme).into_any_element()),
        (None, None) => None,
    }
}

/// The image, cropped to fill the circle. GPUI swaps the fallback in when it fails to load.
fn image(
    source: ImageSource,
    text: Option<SharedString>,
    grayscale: bool,
    metrics: AvatarMetrics,
    theme: &Theme,
) -> Img {
    let image = img(source)
        .size_full()
        .rounded_full()
        .object_fit(ObjectFit::Cover)
        .grayscale(grayscale);
    match text {
        Some(text) => {
            let theme = theme.clone();
            image.with_fallback(move || fallback(text.clone(), &metrics, &theme).into_any_element())
        }
        None => image,
    }
}

/// The fallback text, centered on a muted circle.
fn fallback(text: SharedString, metrics: &AvatarMetrics, theme: &Theme) -> Div {
    div()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme.muted)
        .text_color(theme.muted_foreground)
        .text_size(metrics.fallback_text)
        .child(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_default_sized_and_empty() {
        let avatar = Avatar::new();
        assert_eq!(avatar.size, AvatarSize::Default);
        assert!(avatar.image.is_none());
        assert!(avatar.fallback.is_none());
        assert!(avatar.badge.is_none());
        assert!(!avatar.grayscale);
    }

    #[test]
    fn setters_store_values() {
        let avatar = Avatar::new()
            .size(AvatarSize::Large)
            .image("images/shadcn.jpg")
            .fallback("CN")
            .grayscale(true)
            .badge(AvatarBadge::new().icon(IconName::Plus));
        assert_eq!(avatar.size, AvatarSize::Large);
        assert!(avatar.image.is_some());
        assert_eq!(avatar.fallback, Some(SharedString::from("CN")));
        assert!(avatar.grayscale);
        assert_eq!(
            avatar.badge.and_then(|badge| badge.icon),
            Some(IconName::Plus)
        );

        let group = AvatarGroup::new()
            .grayscale(true)
            .child(Avatar::new())
            .children([Avatar::new(), Avatar::new()])
            .count(AvatarGroupCount::new().icon(IconName::Plus).child("+3"));
        assert!(group.grayscale);
        assert_eq!(group.avatars.len(), 3);
        let count = group.count.expect("count was not stored");
        assert_eq!(count.icon, Some(IconName::Plus));
        assert_eq!(count.children.len(), 1);
    }

    #[test]
    fn size_metrics_follow_nova() {
        let theme = Theme::light();
        let cases = [
            (
                AvatarSize::Small,
                AvatarMetrics {
                    size: px(24.),
                    fallback_text: theme.text_xs,
                    badge: px(8.),
                    badge_icon: None,
                    count_icon: px(12.),
                },
            ),
            (
                AvatarSize::Default,
                AvatarMetrics {
                    size: px(32.),
                    fallback_text: theme.text_sm,
                    badge: px(10.),
                    badge_icon: Some(px(8.)),
                    count_icon: px(16.),
                },
            ),
            (
                AvatarSize::Large,
                AvatarMetrics {
                    size: px(40.),
                    fallback_text: theme.text_sm,
                    badge: px(12.),
                    badge_icon: Some(px(8.)),
                    count_icon: px(20.),
                },
            ),
        ];
        for (size, expected) in cases {
            assert_eq!(metrics(size, &theme), expected, "{size:?}");
        }
    }

    #[test]
    fn count_size_follows_the_largest_avatar() {
        let sized = |sizes: &[AvatarSize]| {
            sizes
                .iter()
                .map(|size| Avatar::new().size(*size))
                .collect::<Vec<_>>()
        };
        assert_eq!(count_size(&[]), AvatarSize::Default);
        assert_eq!(
            count_size(&sized(&[AvatarSize::Default])),
            AvatarSize::Default
        );
        assert_eq!(
            count_size(&sized(&[AvatarSize::Default, AvatarSize::Small])),
            AvatarSize::Small
        );
        assert_eq!(
            count_size(&sized(&[AvatarSize::Small, AvatarSize::Large])),
            AvatarSize::Large
        );
    }
}
