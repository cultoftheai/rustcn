//! shadcn `<CodeBlock>` and its parts: a bordered block of code, terminal output or a diff,
//! with an optional header, line numbers, line variants, floating actions and a footer.

mod copied;
mod wrap_width;

use std::panic::Location;

use gpui::{
    AnyElement, App, BoxShadow, Div, ElementId, FontWeight, Hsla, Pixels, SharedString, Stateful,
    StyleRefinement, Window, div, font, point, prelude::*, px, relative, transparent_black,
};

use crate::{
    components::button::{Button, ButtonSize, ButtonVariant},
    icon::{Icon, IconName},
    theme::{ActiveTheme, Theme, ThemeMode},
};

use copied::CopiedState;
use wrap_width::WrapWidth;

/// The hover group of a block, which shows its floating actions.
const GROUP: &str = "code-block";

/// Visual style of a [`CodeBlock`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeBlockVariant {
    #[default]
    Default,
    Destructive,
}

/// Text size and padding of a [`CodeBlock`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeBlockSize {
    #[default]
    Default,
    Small,
}

/// Background and marker of a [`CodeBlockLine`].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeBlockLineVariant {
    #[default]
    Default,
    Added,
    Removed,
    Highlighted,
}

/// A child of a [`CodeBlock`]. [`CodeBlockActions`] as a direct child float at the top right.
pub enum CodeBlockChild {
    Header(CodeBlockHeader),
    Actions(CodeBlockActions),
    Content(CodeBlockContent),
    Footer(CodeBlockFooter),
}

/// A child of a [`CodeBlockHeader`].
pub enum CodeBlockHeaderChild {
    Title(CodeBlockTitle),
    Actions(CodeBlockActions),
}

/// A child of a [`CodeBlockContent`]: a text, split into lines, or one line.
pub enum CodeBlockContentChild {
    Text(SharedString),
    Line(Box<CodeBlockLine>),
}

/// A full width bordered block for code and terminal output.
#[derive(IntoElement, Default)]
pub struct CodeBlock {
    variant: CodeBlockVariant,
    size: CodeBlockSize,
    style: StyleRefinement,
    children: Vec<CodeBlockChild>,
}

/// The row above the content: a [`CodeBlockTitle`] and [`CodeBlockActions`].
#[derive(Default)]
pub struct CodeBlockHeader {
    style: StyleRefinement,
    children: Vec<CodeBlockHeaderChild>,
}

/// The medium weight title of a header, cut to one line, with an optional icon.
#[derive(Default)]
pub struct CodeBlockTitle {
    icon: Option<IconName>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A row of buttons, at the end of a header or floating over a block without header.
#[derive(Default)]
pub struct CodeBlockActions {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A ghost icon button that copies its value to the clipboard and shows a check for two
/// seconds. Its id defaults to the call site of [`CodeBlockCopyButton::new`].
#[derive(IntoElement)]
pub struct CodeBlockCopyButton {
    id: ElementId,
    value: SharedString,
    style: StyleRefinement,
}

/// The scrolling monospace content of a block. Its id defaults to the call site of
/// [`CodeBlockContent::new`].
pub struct CodeBlockContent {
    id: ElementId,
    wrap: bool,
    line_numbers: bool,
    start_line: usize,
    style: StyleRefinement,
    children: Vec<CodeBlockContentChild>,
}

/// One line of a [`CodeBlockContent`].
#[derive(Default)]
pub struct CodeBlockLine {
    variant: CodeBlockLineVariant,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The row below the content.
#[derive(Default)]
pub struct CodeBlockFooter {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(
    CodeBlock,
    CodeBlockHeader,
    CodeBlockTitle,
    CodeBlockActions,
    CodeBlockCopyButton,
    CodeBlockContent,
    CodeBlockLine,
    CodeBlockFooter,
);
impl_parent_element!(
    CodeBlockTitle,
    CodeBlockActions,
    CodeBlockLine,
    CodeBlockFooter
);

impl From<CodeBlockHeader> for CodeBlockChild {
    fn from(header: CodeBlockHeader) -> Self {
        Self::Header(header)
    }
}

impl From<CodeBlockActions> for CodeBlockChild {
    fn from(actions: CodeBlockActions) -> Self {
        Self::Actions(actions)
    }
}

impl From<CodeBlockContent> for CodeBlockChild {
    fn from(content: CodeBlockContent) -> Self {
        Self::Content(content)
    }
}

impl From<CodeBlockFooter> for CodeBlockChild {
    fn from(footer: CodeBlockFooter) -> Self {
        Self::Footer(footer)
    }
}

impl From<CodeBlockTitle> for CodeBlockHeaderChild {
    fn from(title: CodeBlockTitle) -> Self {
        Self::Title(title)
    }
}

impl From<CodeBlockActions> for CodeBlockHeaderChild {
    fn from(actions: CodeBlockActions) -> Self {
        Self::Actions(actions)
    }
}

impl From<&'static str> for CodeBlockContentChild {
    fn from(text: &'static str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for CodeBlockContentChild {
    fn from(text: String) -> Self {
        Self::Text(text.into())
    }
}

impl From<SharedString> for CodeBlockContentChild {
    fn from(text: SharedString) -> Self {
        Self::Text(text)
    }
}

impl From<CodeBlockLine> for CodeBlockContentChild {
    fn from(line: CodeBlockLine) -> Self {
        Self::Line(Box::new(line))
    }
}

impl Default for CodeBlockCopyButton {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Default for CodeBlockContent {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl CodeBlock {
    /// Creates an empty default block.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the visual style.
    pub fn variant(mut self, variant: CodeBlockVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the text size and padding.
    pub fn size(mut self, size: CodeBlockSize) -> Self {
        self.size = size;
        self
    }

    /// Adds a header, floating actions, a content or a footer.
    pub fn child(mut self, child: impl Into<CodeBlockChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds headers, floating actions, contents or footers.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<CodeBlockChild>>,
    ) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl CodeBlockHeader {
    /// Creates an empty header.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a title or actions.
    pub fn child(mut self, child: impl Into<CodeBlockHeaderChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds titles or actions.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<CodeBlockHeaderChild>>,
    ) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl CodeBlockTitle {
    /// Creates an empty title.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows a 14px icon before the text.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

impl CodeBlockActions {
    /// Creates an empty actions row.
    pub fn new() -> Self {
        Self::default()
    }
}

impl CodeBlockCopyButton {
    /// Creates a copy button with an empty value, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            value: SharedString::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the text that a click writes to the clipboard.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }
}

impl CodeBlockContent {
    /// Creates an empty content, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            wrap: false,
            line_numbers: false,
            start_line: 1,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Wraps long lines at the content width instead of scrolling them sideways.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Shows a line number before each line.
    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    /// Sets the number of the first line.
    pub fn start_line(mut self, start_line: usize) -> Self {
        self.start_line = start_line;
        self
    }

    /// Adds a text, split into lines, or one line.
    pub fn child(mut self, child: impl Into<CodeBlockContentChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds texts or lines.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<CodeBlockContentChild>>,
    ) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl CodeBlockLine {
    /// Creates an empty default line.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the background and marker.
    pub fn variant(mut self, variant: CodeBlockLineVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl CodeBlockFooter {
    /// Creates an empty footer.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let theme = &theme;
        let colors = colors(self.variant, theme);
        let has = |part: fn(&CodeBlockChild) -> bool| self.children.iter().any(part);
        let metrics = metrics(
            self.size,
            has(|child| matches!(child, CodeBlockChild::Header(_))),
            has(|child| matches!(child, CodeBlockChild::Footer(_))),
            theme,
        );
        let mut root = frame(&colors, &metrics, theme);
        root.style().refine(&self.style);
        let (floating, parts): (Vec<_>, Vec<_>) = self
            .children
            .into_iter()
            .partition(|child| matches!(child, CodeBlockChild::Actions(_)));
        root.children(
            parts
                .into_iter()
                .chain(floating)
                .map(|child| child.render(&colors, &metrics, window, cx, theme)),
        )
    }
}

impl RenderOnce for CodeBlockCopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| CopiedState::new());
        let icon = if state.read(cx).copied() {
            IconName::Check
        } else {
            IconName::Copy
        };
        let value = self.value;
        let mut button = Button::new()
            .id(self.id)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconExtraSmall)
            .on_click(move |_, _, cx| state.update(cx, |state, cx| state.copy(value.clone(), cx)));
        button.style().refine(&self.style);
        button.child(Icon::new(icon).size_3())
    }
}

impl CodeBlockChild {
    /// Renders the part with the colors and metrics of its block.
    fn render(
        self,
        colors: &CodeBlockColors,
        metrics: &CodeBlockMetrics,
        window: &mut Window,
        cx: &mut App,
        theme: &Theme,
    ) -> AnyElement {
        match self {
            Self::Header(header) => header.render(colors, metrics).into_any_element(),
            Self::Actions(actions) => actions.floating(metrics, theme).into_any_element(),
            Self::Content(content) => content
                .render(metrics, window, cx, theme)
                .into_any_element(),
            Self::Footer(footer) => footer.render(colors, metrics).into_any_element(),
        }
    }
}

impl CodeBlockHeader {
    /// The row of the title and the actions, in the header color.
    fn render(self, colors: &CodeBlockColors, metrics: &CodeBlockMetrics) -> Div {
        let mut header = div()
            .flex()
            .flex_none()
            .min_w_0()
            .items_center()
            .gap_2()
            .px(metrics.padding_x)
            .pt(metrics.header_top)
            .text_color(colors.header);
        header.style().refine(&self.style);
        header.children(self.children.into_iter().map(|child| match child {
            CodeBlockHeaderChild::Title(title) => title.render(colors, metrics),
            CodeBlockHeaderChild::Actions(actions) => actions.inline(),
        }))
    }
}

impl CodeBlockTitle {
    /// The optional icon and the text, cut to one line.
    fn render(self, colors: &CodeBlockColors, metrics: &CodeBlockMetrics) -> Div {
        let mut title = div()
            .flex()
            .items_center()
            .gap_1p5()
            .min_w_0()
            .font_weight(FontWeight::MEDIUM)
            .text_size(metrics.text_size)
            .text_color(colors.title);
        title.style().refine(&self.style);
        title
            .children(self.icon.map(|icon| Icon::new(icon).size(px(14.))))
            .child(div().min_w_0().truncate().children(self.children))
    }
}

impl CodeBlockActions {
    /// The actions at the end of a header, pulled out so the buttons do not grow it.
    fn inline(self) -> Div {
        let mut actions = div()
            .ml_auto()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .my(px(-4.))
            .mr(px(-6.));
        actions.style().refine(&self.style);
        actions.children(self.children)
    }

    /// The actions over the top right corner, shown while the pointer is over the block. Each
    /// button sits on the background with a 1px ring.
    fn floating(self, metrics: &CodeBlockMetrics, theme: &Theme) -> Div {
        let mut actions = div()
            .absolute()
            .top(metrics.floating_inset)
            .right(metrics.floating_inset)
            .flex()
            .items_center()
            .gap_1()
            .opacity(0.)
            .group_hover(GROUP, |style| style.opacity(1.));
        actions.style().refine(&self.style);
        actions.children(
            self.children
                .into_iter()
                .map(|child| floating_button(theme).child(child)),
        )
    }
}

impl CodeBlockContent {
    /// The scrolling monospace box of the lines.
    fn render(
        self,
        metrics: &CodeBlockMetrics,
        window: &mut Window,
        cx: &mut App,
        theme: &Theme,
    ) -> Stateful<Div> {
        let lines = into_lines(self.children);
        let numbers = self.line_numbers.then(|| {
            let last_number = self.start_line + lines.len().saturating_sub(1);
            let digit_width = digit_width(window, metrics.text_size, theme);
            (self.start_line, gutter_width(last_number, digit_width))
        });
        let wrap_width = self.wrap.then(|| WrapWidth::of(&self.id, window, cx));
        let measured_width = wrap_width.as_ref().and_then(WrapWidth::get);
        let content = content_box(metrics, theme);
        let mut content = match wrap_width {
            Some(wrap_width) => wrap_width.track(content),
            None => content,
        }
        .id(self.id)
        .overflow_scroll();
        content.style().refine(&self.style);
        let wrap = self.wrap;
        let column = code_column(measured_width).children(lines.into_iter().enumerate().map(
            |(index, line)| {
                let number = numbers.map(|(start, gutter)| (start + index, gutter));
                line.render(number, wrap, metrics, theme)
            },
        ));
        content.child(hide_measured_width(column, measured_width))
    }
}

impl CodeBlockLine {
    /// The line with its padding, background, optional number and marker.
    fn render(
        self,
        number: Option<(usize, Pixels)>,
        wrap: bool,
        metrics: &CodeBlockMetrics,
        theme: &Theme,
    ) -> Div {
        let colors = line_colors(self.variant, theme);
        let mut line = div()
            .relative()
            .flex()
            .flex_none()
            .min_h(metrics.line_height)
            .px(metrics.padding_x)
            .when_some(colors.background, |line, background| line.bg(background))
            .when_some(number, |line, (number, gutter)| {
                line.gap_3().child(line_number(number, gutter, theme))
            });
        line.style().refine(&self.style);
        line.child(
            div()
                .when(wrap, |text| text.flex_1().min_w_0())
                .children(self.children),
        )
        .children(
            colors
                .marker
                .map(|(marker, color)| line_marker(marker, color)),
        )
    }
}

impl CodeBlockFooter {
    /// The row below the content, in the muted color.
    fn render(self, colors: &CodeBlockColors, metrics: &CodeBlockMetrics) -> Div {
        let mut footer = div()
            .flex()
            .flex_none()
            .min_w_0()
            .items_center()
            .gap_2()
            .px(metrics.padding_x)
            .pb(metrics.footer_bottom)
            .text_color(colors.footer);
        footer.style().refine(&self.style);
        footer.children(self.children)
    }
}

/// Colors of a block variant.
#[derive(Debug, PartialEq)]
struct CodeBlockColors {
    border: Hsla,
    background: Hsla,
    foreground: Hsla,
    header: Hsla,
    title: Hsla,
    footer: Hsla,
}

/// The nova colors of each variant.
fn colors(variant: CodeBlockVariant, theme: &Theme) -> CodeBlockColors {
    let dark = theme.mode() == ThemeMode::Dark;
    match variant {
        CodeBlockVariant::Default => CodeBlockColors {
            border: theme.input,
            background: if dark {
                theme.input.opacity(0.3)
            } else {
                transparent_black()
            },
            foreground: theme.foreground,
            header: theme.muted_foreground,
            title: theme.foreground,
            footer: theme.muted_foreground,
        },
        CodeBlockVariant::Destructive => CodeBlockColors {
            border: theme.destructive.opacity(if dark { 0.4 } else { 0.3 }),
            background: transparent_black(),
            foreground: theme.destructive,
            header: theme.destructive,
            title: theme.destructive,
            footer: theme.muted_foreground,
        },
    }
}

/// Text size and spacing of a block size.
#[derive(Debug, PartialEq)]
struct CodeBlockMetrics {
    text_size: Pixels,
    line_height: Pixels,
    padding_x: Pixels,
    header_top: Pixels,
    content_top: Pixels,
    content_bottom: Pixels,
    footer_bottom: Pixels,
    floating_inset: Pixels,
}

/// The nova metrics of each size. A header or a footer takes the padding of the content on
/// its side.
fn metrics(
    size: CodeBlockSize,
    has_header: bool,
    has_footer: bool,
    theme: &Theme,
) -> CodeBlockMetrics {
    let (text_size, padding, below_header, inset) = match size {
        CodeBlockSize::Default => (theme.text_sm, px(12.), px(8.), px(8.)),
        CodeBlockSize::Small => (theme.text_xs, px(10.), px(6.), px(6.)),
    };
    CodeBlockMetrics {
        text_size,
        line_height: text_size * 1.625,
        padding_x: padding,
        header_top: padding,
        content_top: if has_header { below_header } else { padding },
        content_bottom: if has_footer { px(8.) } else { padding },
        footer_bottom: padding,
        floating_inset: inset,
    }
}

/// Background and diff marker of a line variant.
#[derive(Debug, PartialEq)]
struct LineColors {
    background: Option<Hsla>,
    marker: Option<(&'static str, Hsla)>,
}

/// The nova colors of each line variant.
fn line_colors(variant: CodeBlockLineVariant, theme: &Theme) -> LineColors {
    let (background, marker) = match variant {
        CodeBlockLineVariant::Default => (None, None),
        CodeBlockLineVariant::Highlighted => (Some(theme.muted), None),
        CodeBlockLineVariant::Added => (Some(theme.muted), Some(("+", theme.muted_foreground))),
        CodeBlockLineVariant::Removed => (
            Some(theme.destructive.opacity(0.1)),
            Some(("\u{2212}", theme.destructive)),
        ),
    };
    LineColors { background, marker }
}

/// The lines of a text: one trailing newline dropped, then split on newlines.
fn split_lines(text: &str) -> Vec<&str> {
    text.strip_suffix('\n')
        .unwrap_or(text)
        .split('\n')
        .collect()
}

/// The width of the line number column: the widest number, at least 24px.
fn gutter_width(last_number: usize, digit_width: Pixels) -> Pixels {
    let digits = last_number.max(1).ilog10() + 1;
    let width = digit_width * digits as f32;
    if width > px(24.) { width } else { px(24.) }
}

/// The advance of a digit in the code font, or an estimate when the font cannot be measured.
fn digit_width(window: &Window, text_size: Pixels, theme: &Theme) -> Pixels {
    let text_system = window.text_system();
    let font_id = text_system.resolve_font(&font(theme.font_mono.clone()));
    text_system
        .advance(font_id, text_size, '0')
        .map(|advance| advance.width)
        .unwrap_or(text_size * 0.6)
}

/// Every child of a content as lines: a text gives one line per line of text.
fn into_lines(children: Vec<CodeBlockContentChild>) -> Vec<CodeBlockLine> {
    children
        .into_iter()
        .flat_map(|child| match child {
            CodeBlockContentChild::Text(text) => split_lines(&text)
                .into_iter()
                .map(|line| CodeBlockLine::new().child(SharedString::from(line.to_string())))
                .collect(),
            CodeBlockContentChild::Line(line) => vec![*line],
        })
        .collect()
}

/// The box of a block, in the colors of its variant.
fn frame(colors: &CodeBlockColors, metrics: &CodeBlockMetrics, theme: &Theme) -> Div {
    div()
        .group(GROUP)
        .relative()
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .rounded(theme.radius_lg)
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .text_color(colors.foreground)
        .text_size(metrics.text_size)
}

/// The monospace box of a content, without its scrolling.
fn content_box(metrics: &CodeBlockMetrics, theme: &Theme) -> Div {
    div()
        .flex()
        .w_full()
        .min_h_0()
        .min_w_0()
        .font_family(theme.font_mono.clone())
        .line_height(metrics.line_height)
        .pt(metrics.content_top)
        .pb(metrics.content_bottom)
}

/// The column of the lines. A wrapping content lays them out at its measured width; before
/// the first measure, and when the content does not wrap, the column is as wide as the
/// longest line and at least as wide as the content.
fn code_column(wrap_width: Option<Pixels>) -> Div {
    let column = div().flex().flex_col().flex_none();
    match wrap_width {
        Some(width) => column.w(width),
        None => column.min_w(relative(1.)).whitespace_nowrap(),
    }
}

/// Keeps a column laid out at its measured width out of the intrinsic width of the
/// ancestors: it sits in a box that is 0px wide when GPUI sizes the ancestors and fills the
/// content afterwards. Without the box the measured width becomes the min-content width of
/// every ancestor, and GPUI then measures a wrapping text next to the block, such as the
/// reply under a `Trace`, about one character wide: the message comes out thousands of
/// pixels high.
fn hide_measured_width(column: Div, measured_width: Option<Pixels>) -> Div {
    match measured_width {
        Some(_) => div().flex_none().w_0().min_w(relative(1.)).child(column),
        None => column,
    }
}

/// The muted, right aligned number of a line.
fn line_number(number: usize, gutter: Pixels, theme: &Theme) -> Div {
    div()
        .flex_none()
        .w(gutter)
        .flex()
        .justify_end()
        .text_color(theme.muted_foreground)
        .child(number.to_string())
}

/// The `+` or `−` of a diff line, 4px from its left edge.
fn line_marker(marker: &'static str, color: Hsla) -> Div {
    div()
        .absolute()
        .top_0()
        .left_1()
        .text_color(color)
        .child(marker)
}

/// The rounded background and 1px ring of a floating action button.
fn floating_button(theme: &Theme) -> Div {
    div()
        .rounded(theme.radius_md)
        .bg(theme.background)
        .shadow(vec![BoxShadow {
            color: theme.foreground.opacity(0.1),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(1.),
        }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let block = CodeBlock::new();
        assert_eq!(block.variant, CodeBlockVariant::Default);
        assert_eq!(block.size, CodeBlockSize::Default);
        assert!(block.children.is_empty());
        let content = CodeBlockContent::new();
        assert_eq!(content.start_line, 1);
        assert!(!content.wrap);
        assert!(!content.line_numbers);
        assert!(content.children.is_empty());
        assert_eq!(CodeBlockLine::new().variant, CodeBlockLineVariant::Default);
        assert!(CodeBlockTitle::new().icon.is_none());
        assert!(CodeBlockCopyButton::new().value.is_empty());
    }

    #[test]
    fn setters_store_values() {
        let block = CodeBlock::new()
            .variant(CodeBlockVariant::Destructive)
            .size(CodeBlockSize::Small)
            .child(CodeBlockHeader::new().children([
                CodeBlockHeaderChild::from(CodeBlockTitle::new().icon(IconName::Terminal)),
                CodeBlockActions::new().into(),
            ]))
            .children([CodeBlockActions::new()])
            .child(CodeBlockContent::new())
            .child(CodeBlockFooter::new());
        assert_eq!(block.variant, CodeBlockVariant::Destructive);
        assert_eq!(block.size, CodeBlockSize::Small);
        assert_eq!(block.children.len(), 4);
        let CodeBlockChild::Header(header) = &block.children[0] else {
            panic!("the first child is not a header");
        };
        let CodeBlockHeaderChild::Title(title) = &header.children[0] else {
            panic!("the first header child is not a title");
        };
        assert_eq!(title.icon, Some(IconName::Terminal));

        let content = CodeBlockContent::new()
            .id("logs")
            .wrap(true)
            .line_numbers(true)
            .start_line(995)
            .child("a\nb")
            .children([CodeBlockLine::new()
                .variant(CodeBlockLineVariant::Added)
                .child("c")]);
        assert_eq!(content.id, ElementId::Name("logs".into()));
        assert!(content.wrap);
        assert!(content.line_numbers);
        assert_eq!(content.start_line, 995);
        assert_eq!(content.children.len(), 2);
        let CodeBlockContentChild::Line(line) = &content.children[1] else {
            panic!("the second child is not a line");
        };
        assert_eq!(line.variant, CodeBlockLineVariant::Added);
        assert_eq!(line.children.len(), 1);

        let button = CodeBlockCopyButton::new().id("copy").value("pnpm build");
        assert_eq!(button.id, ElementId::Name("copy".into()));
        assert_eq!(button.value, SharedString::from("pnpm build"));
    }

    #[test]
    fn id_defaults_to_call_site() {
        assert_ne!(CodeBlockCopyButton::new().id, CodeBlockCopyButton::new().id);
        assert_ne!(CodeBlockContent::new().id, CodeBlockContent::new().id);
    }

    #[test]
    fn variant_colors_use_theme_tokens() {
        let light = Theme::light();
        let dark = Theme::dark();
        let none = transparent_black();
        let cases = [
            (
                &light,
                CodeBlockVariant::Default,
                light.input,
                none,
                light.foreground,
                light.muted_foreground,
                light.foreground,
            ),
            (
                &dark,
                CodeBlockVariant::Default,
                dark.input,
                dark.input.opacity(0.3),
                dark.foreground,
                dark.muted_foreground,
                dark.foreground,
            ),
            (
                &light,
                CodeBlockVariant::Destructive,
                light.destructive.opacity(0.3),
                none,
                light.destructive,
                light.destructive,
                light.destructive,
            ),
            (
                &dark,
                CodeBlockVariant::Destructive,
                dark.destructive.opacity(0.4),
                none,
                dark.destructive,
                dark.destructive,
                dark.destructive,
            ),
        ];
        for (theme, variant, border, background, foreground, header, title) in cases {
            let expected = CodeBlockColors {
                border,
                background,
                foreground,
                header,
                title,
                footer: theme.muted_foreground,
            };
            assert_eq!(
                colors(variant, theme),
                expected,
                "{variant:?} {:?}",
                theme.mode()
            );
        }
    }

    #[test]
    fn metrics_follow_nova() {
        let theme = Theme::light();
        let cases = [
            (CodeBlockSize::Default, false, false, 14., 12., 12., 12., 8.),
            (CodeBlockSize::Default, true, true, 14., 12., 8., 8., 8.),
            (CodeBlockSize::Small, false, false, 12., 10., 10., 10., 6.),
            (CodeBlockSize::Small, true, true, 12., 10., 6., 8., 6.),
        ];
        for (size, has_header, has_footer, text, padding, top, bottom, inset) in cases {
            let expected = CodeBlockMetrics {
                text_size: px(text),
                line_height: px(text * 1.625),
                padding_x: px(padding),
                header_top: px(padding),
                content_top: px(top),
                content_bottom: px(bottom),
                footer_bottom: px(padding),
                floating_inset: px(inset),
            };
            assert_eq!(
                metrics(size, has_header, has_footer, &theme),
                expected,
                "{size:?} header {has_header} footer {has_footer}"
            );
        }
    }

    #[test]
    fn line_colors_use_theme_tokens() {
        let theme = Theme::light();
        let cases = [
            (CodeBlockLineVariant::Default, None, None),
            (CodeBlockLineVariant::Highlighted, Some(theme.muted), None),
            (
                CodeBlockLineVariant::Added,
                Some(theme.muted),
                Some(("+", theme.muted_foreground)),
            ),
            (
                CodeBlockLineVariant::Removed,
                Some(theme.destructive.opacity(0.1)),
                Some(("\u{2212}", theme.destructive)),
            ),
        ];
        for (variant, background, marker) in cases {
            assert_eq!(
                line_colors(variant, &theme),
                LineColors { background, marker },
                "{variant:?}"
            );
        }
    }

    #[test]
    fn split_lines_drops_one_trailing_newline() {
        assert_eq!(split_lines("a\n\nb\n"), ["a", "", "b"]);
        assert_eq!(split_lines("a\n\n"), ["a", ""]);
        assert_eq!(split_lines("  a  "), ["  a  "]);
        assert_eq!(split_lines(""), [""]);
    }

    #[test]
    fn gutter_fits_the_widest_line_number() {
        assert_eq!(gutter_width(8, px(7.)), px(24.));
        assert_eq!(gutter_width(1005, px(7.)), px(28.));
    }
}
