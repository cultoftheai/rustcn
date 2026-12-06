//! shadcn `<Field>`.

use std::panic::Location;

use gpui::{
    AlignItems, AnyElement, App, ClickEvent, Component, Div, ElementId, FontWeight, Hsla, Pixels,
    Refineable, Stateful, StyleRefinement, Window, div, prelude::*, px, relative,
    transparent_black,
};

use crate::{
    components::{checkbox::Checkbox, label, radio_group::RadioGroup, separator::Separator},
    theme::{ActiveTheme, Theme, ThemeMode},
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The direction of a [`Field`]: a column (default) or a centered row.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// The text size of a [`FieldLegend`]: a 16px legend (default) or a 14px label.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldLegendVariant {
    #[default]
    Legend,
    Label,
}

/// Groups fields under a [`FieldLegend`]: the legends on top, the other children below in a
/// column 16px apart, 12px when one of them is a [`RadioGroup`].
#[derive(IntoElement, Default)]
pub struct FieldSet {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The medium title of a [`FieldSet`], 6px above its content.
#[derive(IntoElement, Default)]
pub struct FieldLegend {
    variant: FieldLegendVariant,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A full-width column of fields 20px apart.
#[derive(IntoElement, Default)]
pub struct FieldGroup {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// One control with its label, description and error, 8px apart, in a full-width column or
/// row.
#[derive(IntoElement, Default)]
pub struct Field {
    orientation: FieldOrientation,
    disabled: bool,
    invalid: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A column that groups a label or title with its description, 2px apart, and takes the free
/// width of its row.
#[derive(IntoElement, Default)]
pub struct FieldContent {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The label of a field: a [`Label`](crate::Label) on a `leading-snug` line, 19.25px high. shadcn
/// passes `cn-field-label` as the class name of its `Label`, so `leading-snug` wins over the
/// `leading-none` of `cn-label`.
/// A label that wraps a [`Field`] becomes a bordered choice card. Its id defaults to the call
/// site of [`FieldLabel::new`].
#[derive(IntoElement)]
pub struct FieldLabel {
    id: ElementId,
    checked: bool,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A title styled like a [`FieldLabel`] that names no control.
#[derive(IntoElement, Default)]
pub struct FieldTitle {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A 20px row with a line through its middle and optional centered muted text. It overlaps
/// 8px into the gaps above and below it.
#[derive(IntoElement, Default)]
pub struct FieldSeparator {
    content_background: Option<Hsla>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// Muted helper text of a field.
#[derive(IntoElement, Default)]
pub struct FieldDescription {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The destructive message of a failed validation. Add it only when there is an error.
#[derive(IntoElement, Default)]
pub struct FieldError {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(
    FieldSet,
    FieldLegend,
    FieldGroup,
    Field,
    FieldContent,
    FieldLabel,
    FieldTitle,
    FieldSeparator,
    FieldDescription,
    FieldError,
);
impl_parent_element!(
    FieldSet,
    FieldLegend,
    FieldGroup,
    Field,
    FieldContent,
    FieldLabel,
    FieldTitle,
    FieldSeparator,
    FieldDescription,
    FieldError,
);

impl FieldSet {
    /// Creates an empty field set.
    pub fn new() -> Self {
        Self::default()
    }
}

impl FieldLegend {
    /// Creates an empty legend of the `Legend` variant.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the text size: 16px for `Legend`, 14px for `Label`.
    pub fn variant(mut self, variant: FieldLegendVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl FieldGroup {
    /// Creates an empty group.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Field {
    /// Creates an empty, enabled, valid vertical field.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the direction of the field.
    pub fn orientation(mut self, orientation: FieldOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// shadcn `data-disabled`: dims the labels and titles of the field.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// shadcn `data-invalid`: the text of the field turns destructive.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl FieldContent {
    /// Creates an empty content column.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Default for FieldLabel {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl FieldLabel {
    /// Creates an unchecked label without a click handler, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            checked: false,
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

    /// Highlights a choice card (shadcn `has-data-checked`): the control inside is checked.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Like `htmlFor`: the caller activates or focuses its control.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl FieldTitle {
    /// Creates an empty title.
    pub fn new() -> Self {
        Self::default()
    }
}

impl FieldSeparator {
    /// Creates a separator without text.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the background behind the text, the page background by default. Inside a card,
    /// pass `theme.card` (shadcn `*:data-[slot=field-separator-content]:bg-card`).
    pub fn content_background(mut self, background: impl Into<Hsla>) -> Self {
        self.content_background = Some(background.into());
        self
    }
}

impl FieldDescription {
    /// Creates an empty description.
    pub fn new() -> Self {
        Self::default()
    }
}

impl FieldError {
    /// Creates an empty error message.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for FieldSet {
    fn render(mut self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let parts = parts(&mut self.children);
        let (legends, content): (Vec<_>, Vec<_>) = self
            .children
            .into_iter()
            .zip(parts)
            .partition(|(_, part)| *part == Part::Legend);
        let mut root = div().flex().flex_col();
        root.style().refine(&self.style);
        root.children(legends.into_iter().map(|(legend, _)| legend))
            .child(content_column(content))
    }
}

impl RenderOnce for FieldLegend {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = legend(self.variant, cx.theme());
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for FieldGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().flex().flex_col().w_full().gap_5();
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for Field {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let parts = parts(&mut self.children);
        let placements = field_placements(&parts, self.orientation, self.disabled);
        let mut root = field_base(self.orientation, &parts)
            .when_some(text_color(self.invalid, cx.theme()), |root, color| {
                root.text_color(color)
            });
        root.style().refine(&self.style);
        root.children(placed(self.children, placements))
    }
}

impl RenderOnce for FieldContent {
    fn render(mut self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let parts = parts(&mut self.children);
        let mut root = div()
            .flex()
            .flex_1()
            .min_w_0()
            .flex_col()
            .gap_0p5()
            .line_height(relative(1.375));
        root.style().refine(&self.style);
        root.children(placed(self.children, column_placements(&parts)))
    }
}

impl RenderOnce for FieldLabel {
    fn render(mut self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let card = has_field(&mut self.children);
        let mut root = label::base(self.id, theme)
            .line_height(relative(1.375))
            .when(card, |root| {
                as_card(root, card_colors(self.checked, theme), theme)
            })
            .when_some(self.on_click, |root, handler| root.on_click(handler));
        refine_style(&mut root, &self.style);
        root.children(padded_fields(self.children, card))
    }
}

impl RenderOnce for FieldTitle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div()
            .flex()
            .items_center()
            .gap_2()
            .text_size(cx.theme().text_sm)
            .font_weight(FontWeight::MEDIUM)
            .line_height(px(19.25));
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for FieldSeparator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let background = self.content_background.unwrap_or(theme.background);
        let content = (!self.children.is_empty())
            .then(|| separator_content(self.children, background, theme));
        let mut root = div()
            .relative()
            .flex()
            .justify_center()
            .items_center()
            .w_full()
            .h(px(20.))
            .my(px(-8.))
            .text_size(theme.text_sm)
            .line_height(px(20.));
        root.style().refine(&self.style);
        root.child(separator_line()).children(content)
    }
}

impl RenderOnce for FieldDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut root = div()
            .text_size(theme.text_sm)
            .line_height(px(21.))
            .font_weight(FontWeight::NORMAL)
            .text_color(theme.muted_foreground);
        refine_style(&mut root, &self.style);
        root.children(self.children)
    }
}

impl RenderOnce for FieldError {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut root = div()
            .text_size(theme.text_sm)
            .line_height(px(20.))
            .font_weight(FontWeight::NORMAL)
            .text_color(theme.destructive);
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

/// Which field part a child is, found with `downcast_mut::<Component<_>>()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Legend,
    Label,
    Title,
    Description,
    Content,
    Field,
    RadioGroup,
    Checkbox,
    Other,
}

fn part(child: &mut AnyElement) -> Part {
    if child.downcast_mut::<Component<FieldLegend>>().is_some() {
        Part::Legend
    } else if child.downcast_mut::<Component<FieldLabel>>().is_some() {
        Part::Label
    } else if child.downcast_mut::<Component<FieldTitle>>().is_some() {
        Part::Title
    } else if child
        .downcast_mut::<Component<FieldDescription>>()
        .is_some()
    {
        Part::Description
    } else if child.downcast_mut::<Component<FieldContent>>().is_some() {
        Part::Content
    } else if child.downcast_mut::<Component<Field>>().is_some() {
        Part::Field
    } else if child.downcast_mut::<Component<RadioGroup>>().is_some() {
        Part::RadioGroup
    } else if child.downcast_mut::<Component<Checkbox>>().is_some() {
        Part::Checkbox
    } else {
        Part::Other
    }
}

fn parts(children: &mut [AnyElement]) -> Vec<Part> {
    children.iter_mut().map(part).collect()
}

/// Whether one of the children of a [`FieldLabel`] is a [`Field`]: the label is a card.
fn has_field(children: &mut [AnyElement]) -> bool {
    parts(children).contains(&Part::Field)
}

/// What the parent wraps a child with. `Placement::default()` means no wrapper.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Placement {
    margin_top: Option<Pixels>,
    grows: bool,
    opacity: Option<f32>,
}

/// The placement of every child of a [`Field`].
fn field_placements(
    parts: &[Part],
    orientation: FieldOrientation,
    disabled: bool,
) -> Vec<Placement> {
    let horizontal = orientation == FieldOrientation::Horizontal;
    let beside_content = horizontal && parts.contains(&Part::Content);
    parts
        .iter()
        .enumerate()
        .map(|(ix, part)| Placement {
            margin_top: description_offset(parts, ix).or((beside_content
                && matches!(part, Part::RadioGroup | Part::Checkbox))
            .then_some(px(1.))),
            grows: horizontal && *part == Part::Label,
            opacity: (disabled && matches!(part, Part::Label | Part::Title)).then_some(0.5),
        })
        .collect()
}

/// The placement of every child of a [`FieldContent`], or of the content column of a
/// [`FieldSet`].
fn column_placements(parts: &[Part]) -> Vec<Placement> {
    (0..parts.len())
        .map(|ix| Placement {
            margin_top: description_offset(parts, ix),
            ..Placement::default()
        })
        .collect()
}

/// `px(-4.)` for a description that is the second to last child (`nth-last-2:-mt-1`).
fn description_offset(parts: &[Part], ix: usize) -> Option<Pixels> {
    (parts[ix] == Part::Description && ix + 2 == parts.len()).then_some(px(-4.))
}

/// Wraps each child as its placement says.
fn placed(children: Vec<AnyElement>, placements: Vec<Placement>) -> Vec<AnyElement> {
    children
        .into_iter()
        .zip(placements)
        .map(|(child, placement)| place(child, placement))
        .collect()
}

/// Wraps child in a div with the margin, `flex_auto` and opacity of placement, or returns it
/// unchanged.
fn place(child: AnyElement, placement: Placement) -> AnyElement {
    if placement == Placement::default() {
        return child;
    }
    div()
        .when_some(placement.margin_top, |wrapper, margin| wrapper.mt(margin))
        .when(placement.grows, |wrapper| wrapper.flex_auto())
        .when_some(placement.opacity, |wrapper, opacity| {
            wrapper.opacity(opacity)
        })
        .child(child)
        .into_any_element()
}

/// The column of a [`FieldSet`] below its legends.
fn content_column(content: Vec<(AnyElement, Part)>) -> Div {
    let (children, parts): (Vec<_>, Vec<_>) = content.into_iter().unzip();
    div()
        .flex()
        .flex_col()
        .gap(fieldset_gap(&parts))
        .children(placed(children, column_placements(&parts)))
}

/// `px(12.)` when one of the children is a [`RadioGroup`], else `px(16.)`.
fn fieldset_gap(parts: &[Part]) -> Pixels {
    if parts.contains(&Part::RadioGroup) {
        px(12.)
    } else {
        px(16.)
    }
}

/// The medium legend text: 16px on a 24px line, or 14px on a 20px line for `Label`.
fn legend(variant: FieldLegendVariant, theme: &Theme) -> Div {
    let (size, line) = match variant {
        FieldLegendVariant::Legend => (theme.text_base, px(24.)),
        FieldLegendVariant::Label => (theme.text_sm, px(20.)),
    };
    div()
        .mb_1p5()
        .font_weight(FontWeight::MEDIUM)
        .text_size(size)
        .line_height(line)
}

/// Applies the user style after the base styles of a [`Label`](crate::Label), a [`FieldLabel`]
/// or a [`FieldDescription`].
/// GPUI replaces the whole text style of an element on refine, so a user `font_weight` or
/// `text_center` would drop the base text size, line height and color: the user text
/// properties are merged into the base ones instead.
pub(crate) fn refine_style(root: &mut impl Styled, style: &StyleRefinement) {
    let mut text = root.style().text.clone().unwrap_or_default();
    if let Some(user_text) = &style.text {
        text.refine(user_text);
    }
    root.style().refine(style);
    root.style().text = Some(text);
}

/// The 1px line through the middle of a [`FieldSeparator`].
fn separator_line() -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .top(px(10.))
        .child(Separator::new())
}

/// The muted text of a [`FieldSeparator`], on `background` so the line stops at it.
fn separator_content(children: Vec<AnyElement>, background: Hsla, theme: &Theme) -> Div {
    div()
        .relative()
        .px_2()
        .bg(background)
        .text_color(theme.muted_foreground)
        .children(children)
}

/// The full-width row or column of a [`Field`]. A row beside a [`FieldContent`] aligns to the
/// top.
fn field_base(orientation: FieldOrientation, parts: &[Part]) -> Div {
    let root = div().flex().w_full().gap_2();
    match orientation {
        FieldOrientation::Vertical => root.flex_col(),
        FieldOrientation::Horizontal if parts.contains(&Part::Content) => {
            root.flex_row().items_start()
        }
        FieldOrientation::Horizontal => root.flex_row().items_center(),
    }
}

/// The destructive text color of an invalid field.
fn text_color(invalid: bool, theme: &Theme) -> Option<Hsla> {
    invalid.then_some(theme.destructive)
}

/// The colors of a [`FieldLabel`] that wraps a [`Field`] (a choice card).
#[derive(Clone, Copy, Debug, PartialEq)]
struct CardColors {
    background: Hsla,
    border: Hsla,
    hover: Hsla,
}

fn card_colors(checked: bool, theme: &Theme) -> CardColors {
    let dark = theme.mode() == ThemeMode::Dark;
    match (checked, dark) {
        (false, _) => CardColors {
            background: transparent_black(),
            border: theme.border,
            hover: theme.muted.opacity(0.5),
        },
        (true, false) => CardColors {
            background: theme.primary.opacity(0.05),
            border: theme.primary.opacity(0.3),
            hover: theme.primary.opacity(0.05),
        },
        (true, true) => CardColors {
            background: theme.primary.opacity(0.1),
            border: theme.primary.opacity(0.2),
            hover: theme.primary.opacity(0.1),
        },
    }
}

/// The full-width, rounded, bordered column of a choice card.
fn as_card(root: Stateful<Div>, colors: CardColors, theme: &Theme) -> Stateful<Div> {
    let mut root = root
        .w_full()
        .flex_col()
        .rounded(theme.radius_lg)
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .hover(move |style| style.bg(colors.hover));
    root.style().align_items = Some(AlignItems::Stretch);
    root
}

/// Wraps each [`Field`] child of a card in 10px of padding.
fn padded_fields(mut children: Vec<AnyElement>, card: bool) -> Vec<AnyElement> {
    if !card {
        return children;
    }
    let parts = parts(&mut children);
    children
        .into_iter()
        .zip(parts)
        .map(|(child, part)| match part {
            Part::Field => div().p_2p5().child(child).into_any_element(),
            _ => child,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::radio_group::RadioGroupItem;

    #[test]
    fn defaults() {
        let field = Field::new();
        assert_eq!(field.orientation, FieldOrientation::Vertical);
        assert!(!field.disabled);
        assert!(!field.invalid);
        assert_eq!(FieldLegend::new().variant, FieldLegendVariant::Legend);
        let label = FieldLabel::new();
        assert!(!label.checked);
        assert!(label.on_click.is_none());
        assert_ne!(FieldLabel::new().id, FieldLabel::default().id);
        assert!(FieldSeparator::new().content_background.is_none());
    }

    #[test]
    fn setters_store_values() {
        let field = Field::new()
            .orientation(FieldOrientation::Horizontal)
            .disabled(true)
            .invalid(true)
            .child("Email");
        assert_eq!(field.orientation, FieldOrientation::Horizontal);
        assert!(field.disabled);
        assert!(field.invalid);
        assert_eq!(field.children.len(), 1);
        let legend = FieldLegend::new().variant(FieldLegendVariant::Label);
        assert_eq!(legend.variant, FieldLegendVariant::Label);
        let label = FieldLabel::new()
            .id("plan")
            .checked(true)
            .on_click(|_, _, _| {});
        assert_eq!(label.id, ElementId::Name("plan".into()));
        assert!(label.checked);
        assert!(label.on_click.is_some());
        let card = Theme::light().card;
        let separator = FieldSeparator::new().content_background(card);
        assert_eq!(separator.content_background, Some(card));
    }

    #[test]
    fn placements_follow_parts() {
        let row = field_placements(
            &[Part::Label, Part::Other],
            FieldOrientation::Horizontal,
            false,
        );
        assert!(row[0].grows);
        assert_eq!(row[1], Placement::default());
        let column = field_placements(
            &[Part::Label, Part::Other],
            FieldOrientation::Vertical,
            false,
        );
        assert_eq!(column, vec![Placement::default(); 2]);

        let beside_content = field_placements(
            &[Part::Content, Part::RadioGroup],
            FieldOrientation::Horizontal,
            false,
        );
        assert_eq!(beside_content[1].margin_top, Some(px(1.)));
        let vertical = field_placements(
            &[Part::Content, Part::RadioGroup],
            FieldOrientation::Vertical,
            false,
        );
        assert_eq!(vertical[1].margin_top, None);
        let checkbox_beside_content = field_placements(
            &[Part::Checkbox, Part::Content],
            FieldOrientation::Horizontal,
            false,
        );
        assert_eq!(checkbox_beside_content[0].margin_top, Some(px(1.)));
        let checkbox_beside_label = field_placements(
            &[Part::Checkbox, Part::Label],
            FieldOrientation::Horizontal,
            false,
        );
        assert_eq!(checkbox_beside_label[0].margin_top, None);
        let without_content = field_placements(
            &[Part::Label, Part::RadioGroup],
            FieldOrientation::Horizontal,
            false,
        );
        assert_eq!(without_content[1].margin_top, None);
    }

    #[test]
    fn description_offset_applies_to_second_to_last() {
        let parts = [Part::Label, Part::Description, Part::Other];
        assert_eq!(description_offset(&parts, 1), Some(px(-4.)));
        let last = [Part::Label, Part::Other, Part::Description];
        assert_eq!(description_offset(&last, 2), None);
        let not_description = [Part::Label, Part::Other, Part::Description];
        assert_eq!(description_offset(&not_description, 1), None);
        assert_eq!(column_placements(&parts)[1].margin_top, Some(px(-4.)));
    }

    #[test]
    fn disabled_field_fades_labels_and_titles() {
        let parts = [Part::Label, Part::Title, Part::Other, Part::Description];
        let disabled = field_placements(&parts, FieldOrientation::Vertical, true);
        let opacities: Vec<_> = disabled.iter().map(|p| p.opacity).collect();
        assert_eq!(opacities, [Some(0.5), Some(0.5), None, None]);
        let enabled = field_placements(&parts, FieldOrientation::Vertical, false);
        assert!(enabled.iter().all(|p| p.opacity.is_none()));
    }

    #[test]
    fn invalid_field_text_is_destructive() {
        for theme in [Theme::light(), Theme::dark()] {
            assert_eq!(text_color(true, &theme), Some(theme.destructive));
            assert_eq!(text_color(false, &theme), None);
        }
    }

    #[test]
    fn fieldset_gap_shrinks_beside_radio_group() {
        assert_eq!(
            fieldset_gap(&[Part::Description, Part::RadioGroup]),
            px(12.)
        );
        assert_eq!(fieldset_gap(&[Part::Description, Part::Other]), px(16.));
    }

    #[test]
    fn card_colors_follow_checked_and_mode() {
        let light = Theme::light();
        let dark = Theme::dark();
        let cases = [
            (
                false,
                &light,
                transparent_black(),
                light.border,
                light.muted.opacity(0.5),
            ),
            (
                false,
                &dark,
                transparent_black(),
                dark.border,
                dark.muted.opacity(0.5),
            ),
            (
                true,
                &light,
                light.primary.opacity(0.05),
                light.primary.opacity(0.3),
                light.primary.opacity(0.05),
            ),
            (
                true,
                &dark,
                dark.primary.opacity(0.1),
                dark.primary.opacity(0.2),
                dark.primary.opacity(0.1),
            ),
        ];
        for (checked, theme, background, border, hover) in cases {
            let expected = CardColors {
                background,
                border,
                hover,
            };
            assert_eq!(
                card_colors(checked, theme),
                expected,
                "checked {checked}, {:?}",
                theme.mode()
            );
        }
    }

    #[gpui::test]
    fn part_detects_field_parts(cx: &mut gpui::TestAppContext) {
        cx.update(|_| {
            let mut children = vec![
                FieldLegend::new().into_any_element(),
                FieldLabel::new().into_any_element(),
                FieldTitle::new().into_any_element(),
                FieldDescription::new().into_any_element(),
                FieldContent::new().into_any_element(),
                Field::new().into_any_element(),
                RadioGroup::new()
                    .child(RadioGroupItem::new())
                    .into_any_element(),
                Checkbox::new().into_any_element(),
                div().into_any_element(),
            ];
            assert_eq!(
                parts(&mut children),
                [
                    Part::Legend,
                    Part::Label,
                    Part::Title,
                    Part::Description,
                    Part::Content,
                    Part::Field,
                    Part::RadioGroup,
                    Part::Checkbox,
                    Part::Other,
                ]
            );
        });
    }
}
