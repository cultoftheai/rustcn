//! shadcn `<RadioGroup>`.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Component, Div, ElementId, FocusHandle, FontWeight, Hsla, SharedString,
    Stateful, StyleRefinement, Window, div, prelude::*, px, relative, transparent_black,
};

use crate::{
    components::{field::FieldContent, native_select::invalid_ring},
    focus::{Arrows, Roving, focus_ring, focusable, item_handles, on_press, shows_ring, tab_stop},
    theme::{ActiveTheme, Theme, ThemeMode},
};

type ChangeHandler = dyn Fn(SharedString, &mut Window, &mut App);

/// A set of radio buttons where at most one is checked. Controlled: the checked item is the
/// `value` the caller passes; a click on an unchecked item reports its value to
/// [`RadioGroup::on_change`]. Its id defaults to the call site of [`RadioGroup::new`].
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    value: SharedString,
    disabled: bool,
    on_change: Option<Rc<ChangeHandler>>,
    style: StyleRefinement,
    items: Vec<RadioGroupItem>,
}

/// One radio button of a [`RadioGroup`] followed by its label, the children, identified by
/// its value. A click anywhere on the item checks it.
#[derive(Default)]
pub struct RadioGroupItem {
    value: SharedString,
    disabled: bool,
    invalid: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(RadioGroup, RadioGroupItem);
impl_parent_element!(RadioGroupItem);

impl Default for RadioGroup {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl RadioGroup {
    /// Creates an enabled group without items and without a checked item, identified by its
    /// call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            value: SharedString::default(),
            disabled: false,
            on_change: None,
            style: StyleRefinement::default(),
            items: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the value of the checked item. An empty value checks no item.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Disables every item: half opacity, the not-allowed cursor and no click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the handler called with the value of an unchecked item when it is clicked.
    pub fn on_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Adds an item.
    pub fn child(mut self, item: RadioGroupItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds items.
    pub fn children(mut self, items: impl IntoIterator<Item = RadioGroupItem>) -> Self {
        self.items.extend(items);
        self
    }

    fn render_item(
        &self,
        mut item: RadioGroupItem,
        focus: Option<FocusHandle>,
        ring: bool,
        theme: &Theme,
    ) -> Stateful<Div> {
        let checked = self.checks(&item);
        let content = has_field_content(&mut item.children);
        let base = row(item.value.clone()).when(content, |row| row.items_start());
        let mut row = match focus {
            None => disabled(base),
            Some(handle) => focusable(base, &handle)
                .when_some(self.change_handler(&item.value, checked), |row, handler| {
                    on_press(row, false, handler)
                }),
        };
        row.style().refine(&item.style);
        row.child(
            radio(&colors(checked, item.invalid, theme))
                .when(content, |radio| radio.mt(px(1.)))
                .when(ring, |radio| radio.child(focus_ring(px(8.), theme))),
        )
        .children(item.children)
    }

    /// Whether `item` is the checked item.
    fn checks(&self, item: &RadioGroupItem) -> bool {
        !item.value.is_empty() && item.value == self.value
    }

    /// The arrow keys: they move the focus to an enabled item and check it.
    fn roving(&self, items: &[RadioGroupItem], handles: Vec<FocusHandle>) -> Roving {
        Roving {
            handles,
            enabled: items.iter().map(|item| self.enables(item)).collect(),
            arrows: Arrows::Both,
        }
    }

    fn enables(&self, item: &RadioGroupItem) -> bool {
        !self.disabled && !item.disabled
    }

    /// Reports the value of the item at an index unless it is the checked one.
    fn check_handler(
        &self,
        items: &[RadioGroupItem],
    ) -> impl Fn(usize, &mut Window, &mut App) + 'static {
        let values: Vec<SharedString> = items.iter().map(|item| item.value.clone()).collect();
        let (value, on_change) = (self.value.clone(), self.on_change.clone());
        move |ix, window, cx| {
            if let Some(on_change) = on_change.as_ref().filter(|_| values[ix] != value) {
                on_change(values[ix].clone(), window, cx);
            }
        }
    }

    fn change_handler(
        &self,
        value: &SharedString,
        checked: bool,
    ) -> Option<impl Fn(&mut Window, &mut App) + 'static> {
        let on_change = self.on_change.clone().filter(|_| !checked)?;
        let value = value.clone();
        Some(move |window: &mut Window, cx: &mut App| on_change(value.clone(), window, cx))
    }
}

impl RenderOnce for RadioGroup {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let items = std::mem::take(&mut self.items);
        let handles = item_handles(&self.id, items.len(), window, cx);
        let roving = self.roving(&items, handles.clone());
        let stop = tab_stop(
            &roving.enabled,
            items.iter().position(|item| self.checks(item)),
        );
        let check = self.check_handler(&items);
        let theme = cx.theme();
        let mut root = frame(self.id.clone(), theme);
        root.style().refine(&self.style);
        let rows: Vec<Stateful<Div>> = items
            .into_iter()
            .zip(handles)
            .enumerate()
            .map(|(ix, (item, handle))| {
                let focus = roving.enabled[ix].then(|| handle.tab_stop(stop == Some(ix)));
                let ring = focus
                    .as_ref()
                    .is_some_and(|handle| shows_ring(handle, window, cx));
                self.render_item(item, focus, ring, theme)
            })
            .collect();
        roving.keys(root, check).children(rows)
    }
}

impl RadioGroupItem {
    /// Creates an enabled, valid item with an empty value and no label.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the value that identifies the item in the value of its [`RadioGroup`].
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Disables the item: half opacity, the not-allowed cursor and no click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the radio button in its error state: a destructive border and ring.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

/// The root: a column of items 8px apart, as wide as its parent. The items inherit its 14px
/// medium text whose line is as high as the font, like `Label`. The text style is set here and
/// not on the rows because a text style of the item would replace it whole.
fn frame(id: ElementId, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .text_size(theme.text_sm)
        .line_height(relative(1.))
        .font_weight(FontWeight::MEDIUM)
}

/// An item row: the radio button and the label 12px apart, centered.
fn row(value: SharedString) -> Stateful<Div> {
    div()
        .id(ElementId::Name(value))
        .flex()
        .items_center()
        .gap_3()
}

/// Whether one of the children of an item is a `FieldContent`: the row aligns to the top and
/// the radio moves down to the first line of the label.
fn has_field_content(children: &mut [AnyElement]) -> bool {
    children
        .iter_mut()
        .any(|child| child.downcast_mut::<Component<FieldContent>>().is_some())
}

/// The look of a disabled item: half transparent with the not-allowed cursor.
fn disabled(row: Stateful<Div>) -> Stateful<Div> {
    row.opacity(0.5).cursor_not_allowed()
}

/// The colors of a radio button.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RadioColors {
    background: Hsla,
    border: Hsla,
    /// `ring-3` of an invalid radio.
    ring: Option<Hsla>,
    /// The dot of a checked radio.
    indicator: Option<Hsla>,
}

fn colors(checked: bool, invalid: bool, theme: &Theme) -> RadioColors {
    let dark = theme.mode() == ThemeMode::Dark;
    let background = match (checked, dark) {
        (true, _) => theme.primary,
        (false, true) => theme.input.opacity(0.3),
        (false, false) => transparent_black(),
    };
    let border = match (invalid, checked, dark) {
        (true, _, true) => theme.destructive.opacity(0.5),
        (true, false, false) => theme.destructive,
        (_, true, _) => theme.primary,
        (false, false, _) => theme.input,
    };
    let ring = invalid.then(|| theme.destructive.opacity(if dark { 0.4 } else { 0.2 }));
    RadioColors {
        background,
        border,
        ring,
        indicator: checked.then_some(theme.primary_foreground),
    }
}

/// The 16px circle, with the 8px dot of a checked radio in its center and the ring of an
/// invalid one around it.
fn radio(colors: &RadioColors) -> Div {
    div()
        .relative()
        .flex_shrink_0()
        .size(px(16.))
        .rounded_full()
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .flex()
        .items_center()
        .justify_center()
        .when_some(colors.ring, |radio, ring| {
            radio.child(invalid_ring(ring, px(8.)))
        })
        .when_some(colors.indicator, |radio, color| {
            radio.child(div().size_2().rounded_full().bg(color))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let group = RadioGroup::new()
            .id("density")
            .value("compact")
            .disabled(true)
            .on_change(|_, _, _| {})
            .child(RadioGroupItem::new().value("default"))
            .children([RadioGroupItem::new().value("compact")]);
        assert_eq!(group.id, ElementId::Name("density".into()));
        assert_eq!(group.value, SharedString::from("compact"));
        assert!(group.disabled);
        assert!(group.on_change.is_some());
        assert_eq!(group.items.len(), 2);

        let item = RadioGroupItem::new()
            .value("email")
            .disabled(true)
            .invalid(true)
            .child("Email only");
        assert_eq!(item.value, SharedString::from("email"));
        assert!(item.disabled);
        assert!(item.invalid);
        assert_eq!(item.children.len(), 1);
    }

    #[test]
    fn defaults() {
        let group = RadioGroup::new();
        assert!(group.value.is_empty());
        assert!(!group.disabled);
        assert!(group.on_change.is_none());
        assert!(group.items.is_empty());

        let item = RadioGroupItem::new();
        assert!(item.value.is_empty());
        assert!(!item.disabled);
        assert!(!item.invalid);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = RadioGroup::new();
        let second = RadioGroup::new();
        assert_ne!(first.id, second.id);
    }

    #[gpui::test]
    fn field_content_child_moves_radio_to_first_line(cx: &mut gpui::TestAppContext) {
        cx.update(|_| {
            assert!(has_field_content(&mut [
                FieldContent::new().into_any_element()
            ]));
            assert!(!has_field_content(&mut ["Email".into_any_element()]));
        });
    }

    #[test]
    fn disabled_item_is_half_transparent() {
        let mut row = disabled(div().id("item"));
        assert_eq!(row.style().opacity, Some(0.5));
    }

    #[test]
    fn colors_follow_checked_invalid_and_mode() {
        let light = Theme::light();
        let dark = Theme::dark();
        let none = None;
        let cases = [
            (
                false,
                false,
                &light,
                transparent_black(),
                light.input,
                none,
                none,
            ),
            (
                false,
                false,
                &dark,
                dark.input.opacity(0.3),
                dark.input,
                none,
                none,
            ),
            (
                true,
                false,
                &light,
                light.primary,
                light.primary,
                none,
                Some(light.primary_foreground),
            ),
            (
                true,
                false,
                &dark,
                dark.primary,
                dark.primary,
                none,
                Some(dark.primary_foreground),
            ),
            (
                false,
                true,
                &light,
                transparent_black(),
                light.destructive,
                Some(light.destructive.opacity(0.2)),
                none,
            ),
            (
                false,
                true,
                &dark,
                dark.input.opacity(0.3),
                dark.destructive.opacity(0.5),
                Some(dark.destructive.opacity(0.4)),
                none,
            ),
            (
                true,
                true,
                &light,
                light.primary,
                light.primary,
                Some(light.destructive.opacity(0.2)),
                Some(light.primary_foreground),
            ),
            (
                true,
                true,
                &dark,
                dark.primary,
                dark.destructive.opacity(0.5),
                Some(dark.destructive.opacity(0.4)),
                Some(dark.primary_foreground),
            ),
        ];
        for (checked, invalid, theme, background, border, ring, indicator) in cases {
            let expected = RadioColors {
                background,
                border,
                ring,
                indicator,
            };
            assert_eq!(
                colors(checked, invalid, theme),
                expected,
                "checked {checked}, invalid {invalid}, {:?}",
                theme.mode()
            );
        }
    }
}
