//! shadcn `<ToggleGroup>`.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Corners, Div, ElementId, FocusHandle, Pixels, SharedString, Stateful,
    StyleRefinement, Window, div, prelude::*, px,
};

use crate::{
    components::toggle::{Toggle, ToggleSize, ToggleVariant},
    focus::{Arrows, Roving, item_handles, tab_stop},
    icon::Icon,
    theme::ActiveTheme,
};

/// The direction of a [`ToggleGroup`]: a row (default) or a column.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleGroupOrientation {
    #[default]
    Horizontal,
    Vertical,
}

type ChangeHandler = dyn Fn(Vec<SharedString>, &mut Window, &mut App);

/// A set of [`ToggleGroupItem`]s. Controlled: the pressed items are the `value` the caller
/// passes; a click on an item reports the new value to [`ToggleGroup::on_change`].
/// Its id defaults to the call site of [`ToggleGroup::new`].
#[derive(IntoElement)]
pub struct ToggleGroup {
    id: ElementId,
    value: Vec<SharedString>,
    multiple: bool,
    variant: ToggleVariant,
    size: ToggleSize,
    spacing: Pixels,
    orientation: ToggleGroupOrientation,
    disabled: bool,
    on_change: Option<Rc<ChangeHandler>>,
    style: StyleRefinement,
    items: Vec<ToggleGroupItem>,
}

/// One two-state button of a [`ToggleGroup`], identified by its value.
#[derive(Default)]
pub struct ToggleGroupItem {
    value: SharedString,
    icon: Option<Icon>,
    disabled: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(ToggleGroup, ToggleGroupItem);
impl_parent_element!(ToggleGroupItem);

impl Default for ToggleGroup {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl ToggleGroup {
    /// Creates a single selection group without items, 8px apart, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            value: Vec::new(),
            multiple: false,
            variant: ToggleVariant::default(),
            size: ToggleSize::default(),
            spacing: px(8.),
            orientation: ToggleGroupOrientation::default(),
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

    /// Sets the values of the pressed items.
    pub fn value(mut self, value: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.value = value.into_iter().map(Into::into).collect();
        self
    }

    /// Allows several items to be pressed at the same time.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Sets the visual style of every item.
    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size of every item.
    pub fn size(mut self, size: ToggleSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the gap between the items. With `px(0.)` the items are connected.
    pub fn spacing(mut self, spacing: Pixels) -> Self {
        self.spacing = spacing;
        self
    }

    /// Lays the items out in a row or in a column.
    pub fn orientation(mut self, orientation: ToggleGroupOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Disables every item: half opacity, no hover and no click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the handler called with the new value when an item is clicked.
    pub fn on_change(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Adds an item.
    pub fn child(mut self, item: ToggleGroupItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds items.
    pub fn children(mut self, items: impl IntoIterator<Item = ToggleGroupItem>) -> Self {
        self.items.extend(items);
        self
    }

    fn render_item(
        &self,
        ix: usize,
        count: usize,
        item: ToggleGroupItem,
        focus: FocusHandle,
        radius: Pixels,
    ) -> Toggle {
        let toggle = Toggle::new()
            .id(ElementId::Name(item.value.clone()))
            .focus_handle(focus)
            .variant(self.variant)
            .size(self.size)
            .pressed(self.value.contains(&item.value))
            .disabled(self.disabled || item.disabled)
            .when_some(item.icon, |toggle, icon| toggle.icon(icon))
            .when_some(self.change_handler(&item.value), |toggle, handler| {
                toggle.on_change(handler)
            });
        let mut toggle = if self.spacing == px(0.) {
            let joint = joint(ix, count, self.orientation, self.variant, radius);
            joined(toggle, &joint, self.orientation)
        } else {
            toggle
        };
        toggle.style().refine(&item.style);
        toggle.children(item.children)
    }

    fn change_handler(
        &self,
        item: &SharedString,
    ) -> Option<impl Fn(bool, &mut Window, &mut App) + 'static> {
        let on_change = self.on_change.clone()?;
        let next = toggled(&self.value, item, self.multiple);
        Some(move |_: bool, window: &mut Window, cx: &mut App| on_change(next.clone(), window, cx))
    }

    /// The arrow keys of the orientation: they move the focus between the enabled items.
    fn roving(&self, items: &[ToggleGroupItem], handles: Vec<FocusHandle>) -> Roving {
        Roving {
            handles,
            enabled: items
                .iter()
                .map(|item| !self.disabled && !item.disabled)
                .collect(),
            arrows: match self.orientation {
                ToggleGroupOrientation::Horizontal => Arrows::Horizontal,
                ToggleGroupOrientation::Vertical => Arrows::Vertical,
            },
        }
    }
}

impl RenderOnce for ToggleGroup {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let radius = cx.theme().radius_lg;
        let items = std::mem::take(&mut self.items);
        let count = items.len();
        let handles = item_handles(&self.id, count, window, cx);
        let roving = self.roving(&items, handles.clone());
        let pressed = items
            .iter()
            .position(|item| self.value.contains(&item.value));
        let stop = tab_stop(&roving.enabled, pressed);
        let mut root = frame(self.id.clone(), self.orientation, self.spacing);
        root.style().refine(&self.style);
        let toggles: Vec<Toggle> = items
            .into_iter()
            .zip(handles)
            .enumerate()
            .map(|(ix, (item, handle))| {
                let focus = handle.tab_stop(stop == Some(ix));
                self.render_item(ix, count, item, focus, radius)
            })
            .collect();
        roving.keys(root, |_, _, _| {}).children(toggles)
    }
}

impl ToggleGroupItem {
    /// Creates an item with an empty value, no icon and no content.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the value that identifies the item in the value of its [`ToggleGroup`].
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Shows an icon before the children, sized by the group size. Takes an
    /// [`IconName`](crate::IconName) or an [`Icon`].
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Disables the item: half opacity, no hover and no click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// The root: a row of items centered on its cross axis, or a column of items stretched to the
/// width of the widest one.
fn frame(id: ElementId, orientation: ToggleGroupOrientation, spacing: Pixels) -> Stateful<Div> {
    let root = div().id(id).flex().gap(spacing);
    match orientation {
        ToggleGroupOrientation::Horizontal => root.flex_row().items_center(),
        ToggleGroupOrientation::Vertical => root.flex_col(),
    }
}

/// The value after a click on `item`: a pressed item is released; a released item replaces the
/// value, or joins it in multiple mode.
fn toggled(value: &[SharedString], item: &SharedString, multiple: bool) -> Vec<SharedString> {
    match (value.contains(item), multiple) {
        (true, _) => value
            .iter()
            .filter(|pressed| *pressed != item)
            .cloned()
            .collect(),
        (false, true) => value.iter().cloned().chain([item.clone()]).collect(),
        (false, false) => vec![item.clone()],
    }
}

/// The shape of an item of a group with spacing 0.
#[derive(Debug, PartialEq)]
struct Joint {
    /// The outer corners of the first and last items keep the radius, every other corner is 0.
    corners: Corners<Pixels>,
    /// An outline item after the first drops the border it shares with the previous item.
    drops_leading_border: bool,
}

fn joint(
    ix: usize,
    count: usize,
    orientation: ToggleGroupOrientation,
    variant: ToggleVariant,
    radius: Pixels,
) -> Joint {
    let first = if ix == 0 { radius } else { px(0.) };
    let last = if ix + 1 == count { radius } else { px(0.) };
    let corners = match orientation {
        ToggleGroupOrientation::Horizontal => Corners {
            top_left: first,
            bottom_left: first,
            top_right: last,
            bottom_right: last,
        },
        ToggleGroupOrientation::Vertical => Corners {
            top_left: first,
            top_right: first,
            bottom_left: last,
            bottom_right: last,
        },
    };
    Joint {
        corners,
        drops_leading_border: ix > 0 && variant == ToggleVariant::Outline,
    }
}

/// Applies a [`Joint`]: 8px horizontal padding, its corners and the dropped border.
fn joined(toggle: Toggle, joint: &Joint, orientation: ToggleGroupOrientation) -> Toggle {
    let corners = &joint.corners;
    toggle
        .px_2()
        .rounded_tl(corners.top_left)
        .rounded_tr(corners.top_right)
        .rounded_bl(corners.bottom_left)
        .rounded_br(corners.bottom_right)
        .when(joint.drops_leading_border, |toggle| match orientation {
            ToggleGroupOrientation::Horizontal => toggle.border_l_0(),
            ToggleGroupOrientation::Vertical => toggle.border_t_0(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icon::IconName;

    fn values(names: &[&str]) -> Vec<SharedString> {
        names
            .iter()
            .map(|name| SharedString::from(name.to_string()))
            .collect()
    }

    #[test]
    fn setters_store_values() {
        let group = ToggleGroup::new()
            .id("format")
            .value(["bold"])
            .multiple(true)
            .variant(ToggleVariant::Outline)
            .size(ToggleSize::Small)
            .spacing(px(4.))
            .orientation(ToggleGroupOrientation::Vertical)
            .disabled(true)
            .on_change(|_, _, _| {})
            .child(ToggleGroupItem::new().value("bold"))
            .children([ToggleGroupItem::new().value("italic")]);
        assert_eq!(group.id, ElementId::Name("format".into()));
        assert_eq!(group.value, values(&["bold"]));
        assert!(group.multiple);
        assert_eq!(group.variant, ToggleVariant::Outline);
        assert_eq!(group.size, ToggleSize::Small);
        assert_eq!(group.spacing, px(4.));
        assert_eq!(group.orientation, ToggleGroupOrientation::Vertical);
        assert!(group.disabled);
        assert!(group.on_change.is_some());
        assert_eq!(group.items.len(), 2);

        let item = ToggleGroupItem::new()
            .value("bold")
            .icon(IconName::Bold)
            .disabled(true)
            .child("Bold");
        assert_eq!(item.value, SharedString::from("bold"));
        assert_eq!(
            item.icon.map(|icon| icon.path()),
            Some(IconName::Bold.path())
        );
        assert!(item.disabled);
        assert_eq!(item.children.len(), 1);
    }

    #[test]
    fn defaults() {
        let group = ToggleGroup::new();
        assert!(group.value.is_empty());
        assert!(!group.multiple);
        assert_eq!(group.variant, ToggleVariant::Default);
        assert_eq!(group.size, ToggleSize::Default);
        assert_eq!(group.spacing, px(8.));
        assert_eq!(group.orientation, ToggleGroupOrientation::Horizontal);
        assert!(!group.disabled);
        assert!(group.on_change.is_none());

        let item = ToggleGroupItem::new();
        assert_eq!(item.value, SharedString::default());
        assert!(item.icon.is_none());
        assert!(!item.disabled);
    }

    #[test]
    fn id_defaults_to_call_site() {
        let first = ToggleGroup::new();
        let second = ToggleGroup::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn toggled_value_follows_single_and_multiple_modes() {
        let (a, b) = (SharedString::from("a"), SharedString::from("b"));
        assert_eq!(toggled(&[], &a, false), values(&["a"]));
        assert_eq!(toggled(&values(&["a"]), &b, false), values(&["b"]));
        assert_eq!(toggled(&values(&["a"]), &a, false), values(&[]));
        assert_eq!(toggled(&[], &a, true), values(&["a"]));
        assert_eq!(toggled(&values(&["a"]), &b, true), values(&["a", "b"]));
        assert_eq!(toggled(&values(&["a", "b"]), &a, true), values(&["b"]));
    }

    #[test]
    fn joint_rounds_only_the_outer_corners() {
        let r = px(10.);
        let zero = px(0.);
        let corners = |top_left, top_right, bottom_left, bottom_right| Corners {
            top_left,
            top_right,
            bottom_left,
            bottom_right,
        };
        let horizontal = ToggleGroupOrientation::Horizontal;
        let vertical = ToggleGroupOrientation::Vertical;
        let cases = [
            (0, 3, horizontal, corners(r, zero, r, zero)),
            (1, 3, horizontal, corners(zero, zero, zero, zero)),
            (2, 3, horizontal, corners(zero, r, zero, r)),
            (0, 3, vertical, corners(r, r, zero, zero)),
            (1, 3, vertical, corners(zero, zero, zero, zero)),
            (2, 3, vertical, corners(zero, zero, r, r)),
            (0, 1, horizontal, corners(r, r, r, r)),
            (0, 1, vertical, corners(r, r, r, r)),
        ];
        for (ix, count, orientation, expected) in cases {
            assert_eq!(
                joint(ix, count, orientation, ToggleVariant::Default, r).corners,
                expected,
                "{ix} of {count} {orientation:?}"
            );
        }
        let drops = |ix, variant| joint(ix, 3, horizontal, variant, r).drops_leading_border;
        assert!(!drops(0, ToggleVariant::Outline));
        assert!(drops(1, ToggleVariant::Outline));
        assert!(drops(2, ToggleVariant::Outline));
        assert!(!drops(1, ToggleVariant::Default));
    }
}
