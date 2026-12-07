//! shadcn `<Accordion>`.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Div, ElementId, FocusHandle, FontWeight, SharedString, Stateful,
    StyleRefinement, Window, div, prelude::*, px, transparent_black,
};

use crate::{
    focus::{Arrows, Roving, focus_ring, focusable, item_handles, on_press, shows_ring},
    icon::{Icon, IconName},
    theme::{ActiveTheme, Theme},
};

mod panel;

use panel::Panel;

type ChangeHandler = dyn Fn(Vec<SharedString>, &mut Window, &mut App);
type ToggleHandler = Box<dyn Fn(&mut Window, &mut App)>;

/// A vertically stacked set of [`AccordionItem`]s. The open items are the `value` the caller
/// passes; a click on a trigger reports the new value to [`Accordion::on_change`].
/// Its id defaults to the call site of [`Accordion::new`].
#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    value: Vec<SharedString>,
    multiple: bool,
    on_change: Option<Rc<ChangeHandler>>,
    style: StyleRefinement,
    items: Vec<AccordionItem>,
}

/// One section of an [`Accordion`]: a trigger, and the content shown while it is open.
#[derive(Default)]
pub struct AccordionItem {
    value: SharedString,
    trigger: Option<AnyElement>,
    disabled: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(Accordion, AccordionItem);
impl_parent_element!(AccordionItem);

impl Default for Accordion {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Accordion {
    /// Creates an accordion without items, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            value: Vec::new(),
            multiple: false,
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

    /// Sets the values of the open items.
    pub fn value(mut self, value: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.value = value.into_iter().map(Into::into).collect();
        self
    }

    /// Allows several items to be open at the same time.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Sets the handler called with the new value when a trigger is clicked.
    pub fn on_change(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Adds an item.
    pub fn child(mut self, item: AccordionItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds items.
    pub fn children(mut self, items: impl IntoIterator<Item = AccordionItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let mut root = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .w_full()
            .text_color(theme.foreground);
        root.style().refine(&self.style);
        let Self {
            id,
            value,
            multiple,
            on_change,
            items,
            ..
        } = self;
        let count = items.len();
        let roving = roving(&items, item_handles(&id, count, window, cx));
        let mut rendered = Vec::with_capacity(count);
        for (ix, item) in items.into_iter().enumerate() {
            let open = value.contains(&item.value);
            let toggle = on_change
                .as_ref()
                .map(|on_change| toggle_handler(&value, &item.value, multiple, on_change));
            let panel = Panel::sync(&id, &item.value, open, window, cx);
            let focus = roving.enabled[ix].then(|| roving.handles[ix].clone().tab_stop(true));
            let ring = focus
                .as_ref()
                .is_some_and(|handle| shows_ring(handle, window, cx));
            let trigger = Trigger {
                focus,
                ring,
                toggle,
            };
            rendered.push(item.render(&theme, open, panel, ix + 1 == count, trigger));
        }
        roving.keys(root, |_, _, _| {}).children(rendered)
    }
}

impl AccordionItem {
    /// Creates an item with an empty value, no trigger and no content.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the value that identifies the item in the value of its [`Accordion`].
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// Sets the heading that opens and closes the item.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Disables the trigger: muted look and no click handling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn render(
        self,
        theme: &Theme,
        open: bool,
        panel: Panel,
        last: bool,
        trigger: Trigger,
    ) -> AnyElement {
        let mut root = div()
            .flex()
            .flex_col()
            .when(!last, |item| item.border_b_1().border_color(theme.border));
        root.style().refine(&self.style);
        root.child(
            interactive(
                trigger_element(self.value, self.trigger, open, theme),
                trigger.focus,
                trigger.toggle,
            )
            .when(trigger.ring, |trigger| {
                trigger.child(focus_ring(theme.radius_lg, theme))
            }),
        )
        .children(panel.render(content(theme, self.children)))
        .into_any_element()
    }
}

/// What the trigger of an item needs from its [`Accordion`]: its focus handle unless it is
/// disabled, whether it shows the focus ring, and its toggle handler.
struct Trigger {
    focus: Option<FocusHandle>,
    ring: bool,
    toggle: Option<ToggleHandler>,
}

/// Up, Down, Home and End: they move the focus between the enabled triggers.
fn roving(items: &[AccordionItem], handles: Vec<FocusHandle>) -> Roving {
    Roving {
        handles,
        enabled: items.iter().map(|item| !item.disabled).collect(),
        arrows: Arrows::Vertical,
    }
}

fn toggle_handler(
    value: &[SharedString],
    item: &SharedString,
    multiple: bool,
    on_change: &Rc<ChangeHandler>,
) -> ToggleHandler {
    let next = toggled(value, item, multiple);
    let on_change = on_change.clone();
    Box::new(move |window: &mut Window, cx: &mut App| on_change(next.clone(), window, cx))
}

/// The value after a click on `item`: it closes when open; when closed it opens, and in
/// multiple mode it joins the open items.
fn toggled(value: &[SharedString], item: &SharedString, multiple: bool) -> Vec<SharedString> {
    match (value.contains(item), multiple) {
        (true, _) => value.iter().filter(|open| *open != item).cloned().collect(),
        (false, true) => value.iter().cloned().chain([item.clone()]).collect(),
        (false, false) => vec![item.clone()],
    }
}

fn trigger_element(
    id: SharedString,
    label: Option<AnyElement>,
    open: bool,
    theme: &Theme,
) -> Stateful<Div> {
    div()
        .id(ElementId::Name(id))
        .relative()
        .flex()
        .w_full()
        .items_start()
        .justify_between()
        .border_1()
        .border_color(transparent_black())
        .rounded(theme.radius_lg)
        .py_2p5()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .font_weight(FontWeight::MEDIUM)
        .children(label)
        .child(chevron_icon(open, theme))
}

/// The chevron of a trigger: it points down while the item is closed and up while it is open.
fn chevron(open: bool) -> IconName {
    if open {
        IconName::ChevronUp
    } else {
        IconName::ChevronDown
    }
}

fn chevron_icon(open: bool, theme: &Theme) -> Icon {
    Icon::new(chevron(open))
        .ml_auto()
        .text_color(theme.muted_foreground)
}

/// A disabled trigger is muted; an enabled one is focusable and toggled by a click, Space and
/// Enter.
fn interactive(
    trigger: Stateful<Div>,
    focus: Option<FocusHandle>,
    toggle: Option<ToggleHandler>,
) -> Stateful<Div> {
    match (focus, toggle) {
        (None, _) => trigger.opacity(0.5).cursor_default(),
        (Some(handle), Some(toggle)) => on_press(
            focusable(trigger, &handle)
                .cursor_pointer()
                .hover(|style| style.underline()),
            true,
            toggle,
        ),
        (Some(handle), None) => focusable(trigger, &handle),
    }
}

fn content(theme: &Theme, children: Vec<AnyElement>) -> Div {
    div()
        .overflow_hidden()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .pb_2p5()
        .children(children)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(names: &[&str]) -> Vec<SharedString> {
        names
            .iter()
            .map(|name| SharedString::from(name.to_string()))
            .collect()
    }

    #[test]
    fn setters_store_values() {
        let accordion = Accordion::new()
            .id("faq")
            .value(["a"])
            .multiple(true)
            .on_change(|_, _, _| {})
            .child(AccordionItem::new().value("a"))
            .children([AccordionItem::new().value("b")]);
        assert_eq!(accordion.id, ElementId::Name("faq".into()));
        assert_eq!(accordion.value, values(&["a"]));
        assert!(accordion.multiple);
        assert!(accordion.on_change.is_some());
        assert_eq!(accordion.items.len(), 2);

        let item = AccordionItem::new()
            .value("a")
            .trigger("A")
            .disabled(true)
            .child("Body");
        assert_eq!(item.value, SharedString::from("a"));
        assert!(item.trigger.is_some());
        assert!(item.disabled);
        assert_eq!(item.children.len(), 1);
    }

    #[test]
    fn chevron_points_down_while_closed_and_up_while_open() {
        assert_eq!(chevron(false), IconName::ChevronDown);
        assert_eq!(chevron(true), IconName::ChevronUp);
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
}
