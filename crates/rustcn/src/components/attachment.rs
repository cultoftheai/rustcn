//! shadcn `<Attachment>`.

use std::{cell::RefCell, panic::Location, rc::Rc, time::Instant};

use gpui::{
    AbsoluteLength, AnyElement, App, ClickEvent, DefiniteLength, Div, ElementId, FontWeight, Hsla,
    ImageSource, Length, ObjectFit, Pixels, ScrollDelta, ScrollHandle, Stateful, StyleRefinement,
    Window, div, img, point, prelude::*, px,
};

use crate::{
    components::{
        button::{Button, ButtonSize, ButtonVariant},
        spinner::Spinner,
    },
    cover::cover_image,
    icon::{Icon, IconName},
    one_line::{fit_line, one_line},
    theme::{ActiveTheme, Theme},
};

mod scroll_latch;

use scroll_latch::{Axis, ScrollLatch};

/// Upload state of an [`Attachment`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentState {
    Idle,
    Uploading,
    Processing,
    Error,
    #[default]
    Done,
}

/// Dimensions of an [`Attachment`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentSize {
    #[default]
    Default,
    Small,
    ExtraSmall,
}

/// Whether the media sits beside (horizontal) or above (vertical) the content.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// The media slot of an [`Attachment`]: an icon or a spinner on a muted square, or an image
/// that fills it.
#[derive(Clone)]
pub enum AttachmentMedia {
    Icon(IconName),
    Image(ImageSource),
    Spinner,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A file or image attachment: media, a title, a description and actions. Its id defaults to
/// the call site of [`Attachment::new`]; set [`Attachment::id`] when creating attachments in
/// a loop.
#[derive(IntoElement)]
pub struct Attachment {
    id: ElementId,
    state: AttachmentState,
    size: AttachmentSize,
    orientation: AttachmentOrientation,
    media: Option<AttachmentMedia>,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    actions: Vec<AttachmentAction>,
}

/// A ghost icon button at the end of an [`Attachment`]. A click on it never reaches the
/// [`Attachment::on_click`] handler.
#[derive(IntoElement)]
pub struct AttachmentAction {
    id: ElementId,
    icon: Option<IconName>,
    variant: ButtonVariant,
    size: ButtonSize,
    on_click: Option<ClickHandler>,
}

/// A horizontally scrollable row of [`Attachment`]s.
#[derive(IntoElement)]
pub struct AttachmentGroup {
    id: ElementId,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Attachment, AttachmentGroup);
impl_parent_element!(AttachmentGroup);

impl Default for Attachment {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Default for AttachmentAction {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Default for AttachmentGroup {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Attachment {
    /// Creates a done, default sized, horizontal attachment identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            state: AttachmentState::default(),
            size: AttachmentSize::default(),
            orientation: AttachmentOrientation::default(),
            media: None,
            title: None,
            description: None,
            on_click: None,
            style: StyleRefinement::default(),
            actions: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the upload state.
    pub fn state(mut self, state: AttachmentState) -> Self {
        self.state = state;
        self
    }

    /// Sets the size.
    pub fn size(mut self, size: AttachmentSize) -> Self {
        self.size = size;
        self
    }

    /// Places the media beside or above the content.
    pub fn orientation(mut self, orientation: AttachmentOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the media slot.
    pub fn media(mut self, media: AttachmentMedia) -> Self {
        self.media = Some(media);
        self
    }

    /// Sets the title slot: the file name.
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// Sets the description slot: the file metadata.
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    /// Makes the whole card clickable.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    /// Adds an action.
    pub fn child(mut self, action: AttachmentAction) -> Self {
        self.actions.push(action);
        self
    }

    /// Adds actions.
    pub fn children(mut self, actions: impl IntoIterator<Item = AttachmentAction>) -> Self {
        self.actions.extend(actions);
        self
    }
}

impl RenderOnce for Attachment {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let colors = colors(self.state, &theme);
        let has_media = self.media.is_some();
        let has_content = self.title.is_some() || self.description.is_some();
        let metrics = oriented_metrics(
            metrics(self.size, &theme),
            self.orientation,
            card_width(&self.style, has_content),
        );
        let framed = frame(self.id.clone(), &theme, &colors, &metrics);
        let oriented = oriented(framed, self.orientation, has_content);
        let padded = padded(oriented, padding(&metrics, has_media, has_content));
        let mut root = interactive(padded, &colors, self.on_click);
        root.style().refine(&self.style);
        let look = Look {
            state: self.state,
            size: self.size,
            orientation: self.orientation,
            colors,
            metrics,
        };
        let content = has_content.then(|| {
            let texts = (self.title, self.description);
            content(&self.id, texts, &look, &theme, window, cx)
        });
        root.children(
            self.media
                .map(|media| media_element(&self.id, media, &look)),
        )
        .children(content)
        .when(!self.actions.is_empty(), |root| {
            root.child(actions(self.actions, self.orientation))
        })
    }
}

impl AttachmentAction {
    /// Creates a ghost, extra small icon action without icon, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            icon: None,
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconExtraSmall,
            on_click: None,
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the button variant.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the button size.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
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

impl RenderOnce for AttachmentAction {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let handler = self.on_click;
        let button = Button::new()
            .id(self.id)
            .variant(self.variant)
            .size(self.size)
            .on_click(move |event, window, cx| {
                cx.stop_propagation();
                if let Some(handler) = &handler {
                    handler(event, window, cx);
                }
            });
        match self.icon {
            Some(icon) => button.icon_start(icon),
            None => button,
        }
    }
}

impl AttachmentGroup {
    /// Creates an empty group identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl RenderOnce for AttachmentGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scroll_key = ElementId::NamedChild(Box::new(self.id.clone()), "scroll".into());
        let mut root = div()
            .id(self.id)
            .flex()
            .flex_row()
            .min_w_0()
            .gap_3()
            .py_1()
            .overflow_x_scroll();
        root = lock_scroll_axis(root, scroll_key, window, cx);
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

/// Locks each scroll gesture over the group to one axis, like a browser does: a horizontal
/// swipe scrolls only the group and leaves the page still, a vertical swipe scrolls only the
/// page and leaves the group still. GPUI runs the group's own scrolling before this listener.
fn lock_scroll_axis(
    root: Stateful<Div>,
    key: ElementId,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let (handle, latch) = window
        .use_keyed_state(key, cx, |_, _| {
            (
                ScrollHandle::new(),
                Rc::new(RefCell::new(ScrollLatch::default())),
            )
        })
        .read(cx)
        .clone();
    let mut root = root.track_scroll(&handle);
    root.style().restrict_scroll_to_axis = Some(true);
    root.on_scroll_wheel(move |event, window, cx| {
        let delta = event.delta.pixel_delta(window.line_height());
        let precise = matches!(event.delta, ScrollDelta::Pixels(_));
        let axis = latch
            .borrow_mut()
            .axis(event.touch_phase, delta, precise, Instant::now());
        match axis {
            Axis::Horizontal => cx.stop_propagation(),
            Axis::Vertical => {
                let offset = handle.offset();
                handle.set_offset(point(offset.x - delta.x, offset.y));
            }
        }
    })
}

/// Colors of an attachment state.
#[derive(Debug, PartialEq)]
struct AttachmentColors {
    border: Hsla,
    dashed: bool,
    media_background: Hsla,
    media_foreground: Hsla,
    description: Hsla,
    hover_background: Hsla,
}

/// Returns the border, media and description colors of a state.
fn colors(state: AttachmentState, theme: &Theme) -> AttachmentColors {
    let settled = AttachmentColors {
        border: theme.border,
        dashed: false,
        media_background: theme.muted,
        media_foreground: theme.foreground,
        description: theme.muted_foreground,
        hover_background: theme.muted.opacity(0.5),
    };
    match state {
        AttachmentState::Idle => AttachmentColors {
            dashed: true,
            ..settled
        },
        AttachmentState::Uploading | AttachmentState::Processing | AttachmentState::Done => settled,
        AttachmentState::Error => AttachmentColors {
            border: theme.destructive.opacity(0.3),
            media_background: theme.destructive.opacity(0.1),
            media_foreground: theme.destructive,
            description: theme.destructive.opacity(0.8),
            ..settled
        },
    }
}

/// The opacity of image media: dimmed until the upload settles.
fn image_opacity(state: AttachmentState) -> f32 {
    match state {
        AttachmentState::Idle | AttachmentState::Done => 1.,
        AttachmentState::Uploading | AttachmentState::Processing | AttachmentState::Error => 0.6,
    }
}

/// Dimensions of an attachment size.
#[derive(Debug, PartialEq)]
struct AttachmentMetrics {
    gap: Pixels,
    content_padding: (Pixels, Pixels),
    media_padding: Pixels,
    text_size: Pixels,
    radius: Pixels,
    media_side: Pixels,
    media_radius: Pixels,
}

/// The nova dimensions of each size.
fn metrics(size: AttachmentSize, theme: &Theme) -> AttachmentMetrics {
    match size {
        AttachmentSize::Default => AttachmentMetrics {
            gap: px(8.),
            content_padding: (px(10.), px(8.)),
            media_padding: px(8.),
            text_size: theme.text_sm,
            radius: theme.radius_xl,
            media_side: px(40.),
            media_radius: theme.radius_lg,
        },
        AttachmentSize::Small => AttachmentMetrics {
            gap: px(10.),
            content_padding: (px(8.), px(6.)),
            media_padding: px(6.),
            text_size: theme.text_xs,
            radius: theme.radius_xl,
            media_side: px(32.),
            media_radius: theme.radius_lg,
        },
        AttachmentSize::ExtraSmall => AttachmentMetrics {
            gap: px(6.),
            content_padding: (px(6.), px(4.)),
            media_padding: px(4.),
            text_size: theme.text_xs,
            radius: theme.radius_lg,
            media_side: px(28.),
            media_radius: theme.radius_md,
        },
    }
}

/// The horizontal and vertical padding: the media padding when there is media, else the
/// content padding when there is content.
fn padding(metrics: &AttachmentMetrics, has_media: bool, has_content: bool) -> (Pixels, Pixels) {
    match (has_media, has_content) {
        (true, _) => (metrics.media_padding, metrics.media_padding),
        (false, true) => metrics.content_padding,
        (false, false) => (px(0.), px(0.)),
    }
}

/// The side of an icon in the media.
fn icon_size(size: AttachmentSize, orientation: AttachmentOrientation) -> Pixels {
    match (orientation, size) {
        (AttachmentOrientation::Vertical, _) => px(24.),
        (AttachmentOrientation::Horizontal, AttachmentSize::ExtraSmall) => px(14.),
        (AttachmentOrientation::Horizontal, _) => px(16.),
    }
}

/// The side of a spinner in the media: 16px, or 24px in a vertical card.
fn spinner_size(orientation: AttachmentOrientation) -> Pixels {
    match orientation {
        AttachmentOrientation::Horizontal => px(16.),
        AttachmentOrientation::Vertical => px(24.),
    }
}

/// The width of a vertical attachment: wider when it has a title or description.
fn vertical_width(has_content: bool) -> Pixels {
    if has_content { px(120.) } else { px(96.) }
}

/// The width of a vertical card: the pixel width the user set, else the nova width.
fn card_width(style: &StyleRefinement, has_content: bool) -> Pixels {
    match style.size.width {
        Some(Length::Definite(DefiniteLength::Absolute(AbsoluteLength::Pixels(width)))) => width,
        _ => vertical_width(has_content),
    }
}

/// The metrics of an orientation. The square media of a vertical card fills the card inside
/// its padding and border. Its side is computed: a square sized by a percent width comes out
/// 0px high when GPUI measures its parent, and the parent is then laid out too short.
fn oriented_metrics(
    metrics: AttachmentMetrics,
    orientation: AttachmentOrientation,
    card_width: Pixels,
) -> AttachmentMetrics {
    match orientation {
        AttachmentOrientation::Horizontal => metrics,
        AttachmentOrientation::Vertical => AttachmentMetrics {
            media_side: card_width - (metrics.media_padding + px(1.)) * 2.,
            ..metrics
        },
    }
}

/// What the parts of an attachment need to know about it.
struct Look {
    state: AttachmentState,
    size: AttachmentSize,
    orientation: AttachmentOrientation,
    colors: AttachmentColors,
    metrics: AttachmentMetrics,
}

/// The card: border, colors, radius, text size and gap.
fn frame(
    id: ElementId,
    theme: &Theme,
    colors: &AttachmentColors,
    metrics: &AttachmentMetrics,
) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .flex_shrink_0()
        .max_w_full()
        .border_1()
        .border_color(colors.border)
        .when(colors.dashed, |root| root.border_dashed())
        .bg(theme.card)
        .text_color(theme.card_foreground)
        .rounded(metrics.radius)
        .text_size(metrics.text_size)
        .gap(metrics.gap)
}

/// The direction, width and alignment of an orientation.
fn oriented(
    root: Stateful<Div>,
    orientation: AttachmentOrientation,
    has_content: bool,
) -> Stateful<Div> {
    match orientation {
        AttachmentOrientation::Horizontal => root.flex_row().items_center().min_w(px(160.)),
        AttachmentOrientation::Vertical => root.flex_col().w(vertical_width(has_content)),
    }
}

fn padded(root: Stateful<Div>, (x, y): (Pixels, Pixels)) -> Stateful<Div> {
    root.px(x).py(y)
}

/// The hover background and the click handler, when the card is clickable.
fn interactive(
    root: Stateful<Div>,
    colors: &AttachmentColors,
    on_click: Option<ClickHandler>,
) -> Stateful<Div> {
    match on_click {
        Some(handler) => {
            let hover_background = colors.hover_background;
            root.hover(move |style| style.bg(hover_background))
                .on_click(handler)
        }
        None => root,
    }
}

/// The muted square that holds the icon, the spinner or the image. The spinner is keyed by
/// the attachment id, so each attachment turns its own.
fn media_element(id: &ElementId, media: AttachmentMedia, look: &Look) -> Div {
    let square = div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .bg(look.colors.media_background)
        .text_color(look.colors.media_foreground)
        .rounded(look.metrics.media_radius)
        .size(look.metrics.media_side);
    match media {
        AttachmentMedia::Icon(icon) => {
            square.child(Icon::new(icon).size(icon_size(look.size, look.orientation)))
        }
        AttachmentMedia::Image(source) => square.opacity(image_opacity(look.state)).child(
            img(cover_image(source, 1.))
                .size_full()
                .object_fit(ObjectFit::Cover)
                .rounded(look.metrics.media_radius),
        ),
        AttachmentMedia::Spinner => square.child(
            Spinner::new()
                .id(ElementId::NamedChild(
                    Box::new(id.clone()),
                    "spinner".into(),
                ))
                .size(spinner_size(look.orientation)),
        ),
    }
}

/// The title and description column. The title has a 1.25 line height, like `leading-tight`;
/// the description keeps the line height of `text-xs`, 4/3.
fn content(
    id: &ElementId,
    (title, description): (Option<AnyElement>, Option<AnyElement>),
    look: &Look,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let title_height = look.metrics.text_size * 1.25;
    let description_height = theme.text_xs * (4. / 3.);
    let column = div().flex().flex_col().min_w_0();
    let column = match look.orientation {
        AttachmentOrientation::Horizontal => column.flex_1().max_w_full(),
        AttachmentOrientation::Vertical => column.w_full().px_1(),
    };
    let line_id = |part: &'static str| ElementId::NamedChild(Box::new(id.clone()), part.into());
    let title = title.map(|title| {
        let line = (line_id("title"), title, title_height);
        text_line(line, look.orientation, window, cx).font_weight(FontWeight::MEDIUM)
    });
    let description = description.map(|description| {
        let line = (line_id("description"), description, description_height);
        text_line(line, look.orientation, window, cx)
            .mt_0p5()
            .text_size(theme.text_xs)
            .text_color(look.colors.description)
    });
    column.children(title).children(description)
}

/// A line of the content, cut with an ellipsis when it does not fit. In a horizontal card it is
/// as wide as its text, so a card without a width fits its texts; in a vertical card it fills
/// the column.
fn text_line(
    (id, text, line_height): (ElementId, AnyElement, Pixels),
    orientation: AttachmentOrientation,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    match orientation {
        AttachmentOrientation::Horizontal => {
            fit_line(id, vec![text], line_height, window, cx).max_w_full()
        }
        AttachmentOrientation::Vertical => one_line(id, text, line_height, window, cx),
    }
}

/// The actions: at the end of a horizontal row, or floating at the top right corner of a
/// vertical card.
fn actions(actions: Vec<AttachmentAction>, orientation: AttachmentOrientation) -> Div {
    let row = div().relative().flex().flex_none().items_center();
    let row = match orientation {
        AttachmentOrientation::Horizontal => row,
        AttachmentOrientation::Vertical => row.absolute().top_3().right_3().gap_1(),
    };
    row.children(actions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let attachment = Attachment::new();
        assert_eq!(attachment.state, AttachmentState::Done);
        assert_eq!(attachment.size, AttachmentSize::Default);
        assert_eq!(attachment.orientation, AttachmentOrientation::Horizontal);
        assert!(attachment.media.is_none());
        assert!(attachment.title.is_none());
        assert!(attachment.description.is_none());
        assert!(attachment.actions.is_empty());
        assert!(attachment.on_click.is_none());

        let action = AttachmentAction::new();
        assert_eq!(action.variant, ButtonVariant::Ghost);
        assert_eq!(action.size, ButtonSize::IconExtraSmall);
        assert!(action.icon.is_none());
        assert!(action.on_click.is_none());
    }

    #[test]
    fn setters_store_values() {
        let attachment = Attachment::new()
            .id("report")
            .state(AttachmentState::Error)
            .size(AttachmentSize::Small)
            .orientation(AttachmentOrientation::Vertical)
            .media(AttachmentMedia::Icon(IconName::FileText))
            .title("report.pdf")
            .description("PDF")
            .on_click(|_, _, _| {})
            .child(AttachmentAction::new())
            .children([AttachmentAction::new(), AttachmentAction::new()]);
        assert_eq!(attachment.id, ElementId::Name("report".into()));
        assert_eq!(attachment.state, AttachmentState::Error);
        assert_eq!(attachment.size, AttachmentSize::Small);
        assert_eq!(attachment.orientation, AttachmentOrientation::Vertical);
        assert!(matches!(
            attachment.media,
            Some(AttachmentMedia::Icon(IconName::FileText))
        ));
        assert!(attachment.title.is_some());
        assert!(attachment.description.is_some());
        assert!(attachment.on_click.is_some());
        assert_eq!(attachment.actions.len(), 3);

        let attachment = Attachment::new().media(AttachmentMedia::Spinner);
        assert!(matches!(attachment.media, Some(AttachmentMedia::Spinner)));

        let action = AttachmentAction::new()
            .id("remove")
            .icon(IconName::X)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::IconSmall)
            .on_click(|_, _, _| {});
        assert_eq!(action.id, ElementId::Name("remove".into()));
        assert_eq!(action.icon, Some(IconName::X));
        assert_eq!(action.variant, ButtonVariant::Outline);
        assert_eq!(action.size, ButtonSize::IconSmall);
        assert!(action.on_click.is_some());

        let group = AttachmentGroup::new().id("files").child("a");
        assert_eq!(group.id, ElementId::Name("files".into()));
        assert_eq!(group.children.len(), 1);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let (first, second) = (Attachment::new(), Attachment::new());
        assert_ne!(first.id, second.id);
        let (first, second) = (AttachmentAction::new(), AttachmentAction::new());
        assert_ne!(first.id, second.id);
        let (first, second) = (AttachmentGroup::new(), AttachmentGroup::new());
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn state_colors_use_theme_tokens() {
        let theme = Theme::light();
        let settled = |dashed: bool| AttachmentColors {
            border: theme.border,
            dashed,
            media_background: theme.muted,
            media_foreground: theme.foreground,
            description: theme.muted_foreground,
            hover_background: theme.muted.opacity(0.5),
        };
        let cases = [
            (AttachmentState::Idle, settled(true)),
            (AttachmentState::Uploading, settled(false)),
            (AttachmentState::Processing, settled(false)),
            (
                AttachmentState::Error,
                AttachmentColors {
                    border: theme.destructive.opacity(0.3),
                    dashed: false,
                    media_background: theme.destructive.opacity(0.1),
                    media_foreground: theme.destructive,
                    description: theme.destructive.opacity(0.8),
                    hover_background: theme.muted.opacity(0.5),
                },
            ),
            (AttachmentState::Done, settled(false)),
        ];
        for (state, expected) in cases {
            assert_eq!(colors(state, &theme), expected, "{state:?}");
        }
    }

    #[test]
    fn image_opacity_follows_state() {
        let cases = [
            (AttachmentState::Idle, 1.),
            (AttachmentState::Uploading, 0.6),
            (AttachmentState::Processing, 0.6),
            (AttachmentState::Error, 0.6),
            (AttachmentState::Done, 1.),
        ];
        for (state, opacity) in cases {
            assert_eq!(image_opacity(state), opacity, "{state:?}");
        }
    }

    #[test]
    fn size_metrics_follow_nova() {
        let theme = Theme::light();
        let cases = [
            (
                AttachmentSize::Default,
                AttachmentMetrics {
                    gap: px(8.),
                    content_padding: (px(10.), px(8.)),
                    media_padding: px(8.),
                    text_size: theme.text_sm,
                    radius: theme.radius_xl,
                    media_side: px(40.),
                    media_radius: theme.radius_lg,
                },
            ),
            (
                AttachmentSize::Small,
                AttachmentMetrics {
                    gap: px(10.),
                    content_padding: (px(8.), px(6.)),
                    media_padding: px(6.),
                    text_size: theme.text_xs,
                    radius: theme.radius_xl,
                    media_side: px(32.),
                    media_radius: theme.radius_lg,
                },
            ),
            (
                AttachmentSize::ExtraSmall,
                AttachmentMetrics {
                    gap: px(6.),
                    content_padding: (px(6.), px(4.)),
                    media_padding: px(4.),
                    text_size: theme.text_xs,
                    radius: theme.radius_lg,
                    media_side: px(28.),
                    media_radius: theme.radius_md,
                },
            ),
        ];
        for (size, expected) in cases {
            assert_eq!(metrics(size, &theme), expected, "{size:?}");
        }
    }

    #[test]
    fn padding_follows_media_and_content() {
        let theme = Theme::light();
        let cases = [
            (AttachmentSize::Default, 8., (10., 8.)),
            (AttachmentSize::Small, 6., (8., 6.)),
            (AttachmentSize::ExtraSmall, 4., (6., 4.)),
        ];
        for (size, media, (content_x, content_y)) in cases {
            let metrics = metrics(size, &theme);
            assert_eq!(padding(&metrics, true, false), (px(media), px(media)));
            assert_eq!(padding(&metrics, true, true), (px(media), px(media)));
            assert_eq!(
                padding(&metrics, false, true),
                (px(content_x), px(content_y))
            );
            assert_eq!(padding(&metrics, false, false), (px(0.), px(0.)));
        }
    }

    #[test]
    fn vertical_media_fills_the_card_inside_its_padding() {
        let mut wide = StyleRefinement::default();
        wide.size.width = Some(px(200.).into());
        assert_eq!(card_width(&StyleRefinement::default(), true), px(120.));
        assert_eq!(card_width(&StyleRefinement::default(), false), px(96.));
        assert_eq!(card_width(&wide, true), px(200.));
        let base = metrics(AttachmentSize::Default, &Theme::light());
        let vertical = oriented_metrics(base, AttachmentOrientation::Vertical, px(120.));
        assert_eq!(vertical.media_side, px(102.));
        let base = metrics(AttachmentSize::Default, &Theme::light());
        let horizontal = oriented_metrics(base, AttachmentOrientation::Horizontal, px(120.));
        assert_eq!(horizontal.media_side, px(40.));
    }

    #[test]
    fn spinner_size_follows_orientation() {
        assert_eq!(spinner_size(AttachmentOrientation::Horizontal), px(16.));
        assert_eq!(spinner_size(AttachmentOrientation::Vertical), px(24.));
    }

    #[test]
    fn icon_size_follows_size_and_orientation() {
        let cases = [
            (AttachmentSize::Default, 16., 24.),
            (AttachmentSize::Small, 16., 24.),
            (AttachmentSize::ExtraSmall, 14., 24.),
        ];
        for (size, horizontal, vertical) in cases {
            assert_eq!(
                icon_size(size, AttachmentOrientation::Horizontal),
                px(horizontal)
            );
            assert_eq!(
                icon_size(size, AttachmentOrientation::Vertical),
                px(vertical)
            );
        }
    }
}
