//! shadcn `<ButtonGroup>`.

mod joint;

use gpui::{
    AlignItems, AlignSelf, AnyElement, App, Component, Div, FontWeight, StyleRefinement, Window,
    div, prelude::*, px,
};

use crate::{
    components::separator::SeparatorOrientation,
    theme::{ActiveTheme, Theme},
};
pub(crate) use joint::take_joint;
use joint::{Joined, joint};

/// The direction of a [`ButtonGroup`]: a row (default) or a column.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonGroupOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Groups buttons, inputs and selects into one joined control: the children touch, only the
/// outer corners stay rounded and neighbours share one border. A nested group adds 8px.
#[derive(IntoElement, Default)]
pub struct ButtonGroup {
    orientation: ButtonGroupOrientation,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A 1px line between two children of a [`ButtonGroup`]. Vertical by default.
#[derive(IntoElement)]
pub struct ButtonGroupSeparator {
    orientation: SeparatorOrientation,
    style: StyleRefinement,
}

/// Text in a muted, bordered box inside a [`ButtonGroup`].
#[derive(IntoElement, Default)]
pub struct ButtonGroupText {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(ButtonGroup, ButtonGroupSeparator, ButtonGroupText);
impl_parent_element!(ButtonGroup, ButtonGroupText);

impl ButtonGroup {
    /// Creates an empty horizontal group.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the direction of the group.
    pub fn orientation(mut self, orientation: ButtonGroupOrientation) -> Self {
        self.orientation = orientation;
        self
    }
}

impl Default for ButtonGroupSeparator {
    fn default() -> Self {
        Self::new()
    }
}

impl ButtonGroupSeparator {
    /// Creates a vertical separator, for a horizontal group.
    pub fn new() -> Self {
        Self {
            orientation: SeparatorOrientation::Vertical,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the direction of the line: horizontal for a vertical group.
    pub fn orientation(mut self, orientation: SeparatorOrientation) -> Self {
        self.orientation = orientation;
        self
    }
}

impl ButtonGroupText {
    /// Creates an empty text box.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for ButtonGroup {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let nested = has_nested_group(&mut self.children);
        let mut root = base(self.orientation).when(nested, |root| root.gap_2());
        root.style().refine(&self.style);
        root.children(joined(self.children, self.orientation, cx.theme()))
    }
}

impl RenderOnce for ButtonGroupSeparator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = line(self.orientation, cx.theme());
        root.style().refine(&self.style);
        root
    }
}

impl RenderOnce for ButtonGroupText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let joint = take_joint(cx);
        let mut root = text_base(cx.theme()).when_some(joint, |root, joint| joint.apply(root));
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

/// The flex row or column that stretches its children to the same cross size.
fn base(orientation: ButtonGroupOrientation) -> Div {
    let mut root = div().flex();
    root.style().align_items = Some(AlignItems::Stretch);
    root.when(orientation == ButtonGroupOrientation::Vertical, |root| {
        root.flex_col()
    })
}

/// Whether one of the children is a `ButtonGroup`.
fn has_nested_group(children: &mut [AnyElement]) -> bool {
    children
        .iter_mut()
        .any(|child| child.downcast_mut::<Component<ButtonGroup>>().is_some())
}

/// Wraps each child with the joint of its place in the group.
fn joined(
    children: Vec<AnyElement>,
    orientation: ButtonGroupOrientation,
    theme: &Theme,
) -> Vec<Joined> {
    let count = children.len();
    children
        .into_iter()
        .enumerate()
        .map(|(ix, child)| Joined::new(joint(ix, count, orientation, theme), child))
        .collect()
}

/// The separator line: 1px thick in `theme.input`, stretched across the group less 1px at
/// each end.
fn line(orientation: SeparatorOrientation, theme: &Theme) -> Div {
    let mut line = div().relative().flex_none().bg(theme.input);
    line.style().align_self = Some(AlignSelf::Stretch);
    match orientation {
        SeparatorOrientation::Vertical => line.w(px(1.)).my(px(1.)),
        SeparatorOrientation::Horizontal => line.h(px(1.)).mx(px(1.)),
    }
}

/// The muted, bordered box of a [`ButtonGroupText`].
fn text_base(theme: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .bg(theme.muted)
        .border_1()
        .border_color(theme.border)
        .rounded(theme.radius_lg)
        .px_2p5()
        .text_size(theme.text_sm)
        .font_weight(FontWeight::MEDIUM)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let group = ButtonGroup::new();
        assert_eq!(group.orientation, ButtonGroupOrientation::Horizontal);
        assert!(group.children.is_empty());
        assert_eq!(
            ButtonGroup::default().orientation,
            ButtonGroupOrientation::Horizontal
        );
    }

    #[test]
    fn setters_store_values() {
        let group = ButtonGroup::new()
            .orientation(ButtonGroupOrientation::Vertical)
            .child("A")
            .child("B");
        assert_eq!(group.orientation, ButtonGroupOrientation::Vertical);
        assert_eq!(group.children.len(), 2);
        let text = ButtonGroupText::new().child("Text");
        assert_eq!(text.children.len(), 1);
    }

    #[test]
    fn separator_defaults_to_vertical() {
        assert_eq!(
            ButtonGroupSeparator::new().orientation,
            SeparatorOrientation::Vertical
        );
        assert_eq!(
            ButtonGroupSeparator::default().orientation,
            SeparatorOrientation::Vertical
        );
        let separator = ButtonGroupSeparator::new().orientation(SeparatorOrientation::Horizontal);
        assert_eq!(separator.orientation, SeparatorOrientation::Horizontal);
    }

    #[test]
    fn separator_line_follows_orientation() {
        for theme in [Theme::light(), Theme::dark()] {
            let mut vertical = line(SeparatorOrientation::Vertical, &theme);
            let style = vertical.style();
            assert_eq!(style.size.width, Some(px(1.).into()));
            assert_eq!(style.size.height, None);
            assert_eq!(style.margin.top, Some(px(1.).into()));
            assert_eq!(style.margin.bottom, Some(px(1.).into()));
            assert_eq!(style.align_self, Some(AlignSelf::Stretch));
            assert_eq!(style.background, Some(theme.input.into()));
            let mut horizontal = line(SeparatorOrientation::Horizontal, &theme);
            let style = horizontal.style();
            assert_eq!(style.size.height, Some(px(1.).into()));
            assert_eq!(style.size.width, None);
            assert_eq!(style.margin.left, Some(px(1.).into()));
            assert_eq!(style.margin.right, Some(px(1.).into()));
            assert_eq!(style.align_self, Some(AlignSelf::Stretch));
            assert_eq!(style.background, Some(theme.input.into()));
        }
    }

    #[test]
    fn text_uses_muted_background_and_border() {
        for theme in [Theme::light(), Theme::dark()] {
            let mut text = text_base(&theme);
            let style = text.style();
            assert_eq!(style.background, Some(theme.muted.into()));
            assert_eq!(style.border_color, Some(theme.border));
            assert_eq!(style.border_widths.left, Some(px(1.).into()));
            assert_eq!(style.corner_radii.top_left, Some(theme.radius_lg.into()));
        }
    }
}
