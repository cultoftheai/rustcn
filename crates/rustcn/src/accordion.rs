//! shadcn `<Accordion>`.

use std::{cell::Cell, panic::Location, rc::Rc, time::Duration};

use gpui::{
    Animation, AnimationExt, AnyElement, App, Div, ElementId, Entity, FontWeight, Pixels,
    SharedString, Stateful, StyleRefinement, Task, Window, div, prelude::*, px, transparent_black,
};

use crate::{
    icon::{Icon, IconName},
    theme::{ActiveTheme, Theme},
};

type ChangeHandler = dyn Fn(Vec<SharedString>, &mut Window, &mut App);
type ToggleHandler = Box<dyn Fn(&mut Window, &mut App)>;

/// How long an item takes to unfold or fold, like shadcn's `animate-accordion-down`.
const DURATION: Duration = Duration::from_millis(200);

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
        let mut rendered = Vec::with_capacity(count);
        for (ix, item) in items.into_iter().enumerate() {
            let open = value.contains(&item.value);
            let toggle = on_change
                .as_ref()
                .map(|on_change| toggle_handler(&value, &item.value, multiple, on_change));
            let panel = Panel::sync(&id, &item.value, open, window, cx);
            rendered.push(item.render(&theme, open, panel, ix + 1 == count, toggle));
        }
        root.children(rendered)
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
        toggle: Option<ToggleHandler>,
    ) -> AnyElement {
        let mut root = div()
            .flex()
            .flex_col()
            .when(!last, |item| item.border_b_1().border_color(theme.border));
        root.style().refine(&self.style);
        root.child(interactive(
            trigger_element(self.value, self.trigger, open, theme),
            self.disabled,
            toggle,
        ))
        .children(panel.render(content(theme, self.children)))
        .into_any_element()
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
        .flex()
        .w_full()
        .items_start()
        .justify_between()
        .border_1()
        .border_color(transparent_black())
        .rounded(theme.radius_lg)
        .py_2p5()
        .text_size(theme.text_sm)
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

fn interactive(
    trigger: Stateful<Div>,
    disabled: bool,
    toggle: Option<ToggleHandler>,
) -> Stateful<Div> {
    match (disabled, toggle) {
        (true, _) => trigger.opacity(0.5).cursor_default(),
        (false, Some(toggle)) => trigger
            .cursor_pointer()
            .hover(|style| style.underline())
            .on_click(move |_, window, cx| toggle(window, cx)),
        (false, None) => trigger,
    }
}

fn content(theme: &Theme, children: Vec<AnyElement>) -> Div {
    div()
        .overflow_hidden()
        .text_size(theme.text_sm)
        .pb_2p5()
        .children(children)
}

/// Visibility of an item's content: it unfolds and folds over [`DURATION`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Closed,
    Opening,
    Open,
    Closing,
}

/// The phase after a render with `open`. Only the timer of a transition settles
/// `Opening` into `Open` and `Closing` into `Closed`.
fn next_phase(phase: Phase, open: bool) -> Phase {
    match (open, phase) {
        (true, Phase::Open) => Phase::Open,
        (true, _) => Phase::Opening,
        (false, Phase::Closed) => Phase::Closed,
        (false, _) => Phase::Closing,
    }
}

/// The height of the content while it unfolds or folds, from its measured full height and
/// the eased progress of the animation.
fn animated_height(phase: Phase, full: Option<Pixels>, progress: f32) -> Pixels {
    let full = full.unwrap_or(px(0.));
    match phase {
        Phase::Opening => full * progress,
        Phase::Closing => full * (1. - progress),
        Phase::Open | Phase::Closed => full,
    }
}

/// CSS `ease-out`: fast at the start, slow at the end.
fn ease_out(progress: f32) -> f32 {
    1. - (1. - progress).powi(2)
}

/// State of one item, kept while the accordion is in the element tree.
struct ItemState {
    phase: Phase,
    height: Rc<Cell<Option<Pixels>>>,
    transition: Option<Task<()>>,
}

/// The content area of one item in its current phase.
struct Panel {
    key: ElementId,
    phase: Phase,
    height: Rc<Cell<Option<Pixels>>>,
}

impl Panel {
    /// Reads the item state and moves it to the phase that follows `open`.
    fn sync(
        accordion: &ElementId,
        value: &SharedString,
        open: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let key = ElementId::NamedChild(Box::new(accordion.clone()), value.clone());
        let state = window.use_keyed_state(key.clone(), cx, |_, _| ItemState {
            phase: if open { Phase::Open } else { Phase::Closed },
            height: Rc::default(),
            transition: None,
        });
        let current = state.read(cx).phase;
        let phase = next_phase(current, open);
        if phase != current {
            enter(&state, phase, window, cx);
        }
        let height = state.read(cx).height.clone();
        Self { key, phase, height }
    }

    /// The content, clipped to its animated height while it unfolds or folds.
    fn render(self, content: Div) -> Option<AnyElement> {
        if self.phase == Phase::Closed {
            return None;
        }
        let measured = self.height.clone();
        let wrapper = div()
            .flex()
            .flex_col()
            .overflow_hidden()
            .on_children_prepainted(move |bounds, _, _| {
                if let Some(bounds) = bounds.first() {
                    measured.set(Some(bounds.size.height));
                }
            })
            .child(content.flex_none());
        Some(match self.phase {
            Phase::Opening | Phase::Closing => animated(wrapper, self).into_any_element(),
            Phase::Open | Phase::Closed => wrapper.into_any_element(),
        })
    }
}

fn animated(wrapper: Div, panel: Panel) -> impl IntoElement {
    let Panel { key, phase, height } = panel;
    let name = if phase == Phase::Opening {
        "unfold"
    } else {
        "fold"
    };
    wrapper.with_animation(
        ElementId::NamedChild(Box::new(key), name.into()),
        Animation::new(DURATION).with_easing(ease_out),
        move |wrapper, progress| wrapper.h(animated_height(phase, height.get(), progress)),
    )
}

/// Stores `phase` and, for a transition, a timer that settles it after [`DURATION`].
/// Replacing the timer cancels the previous one.
fn enter(state: &Entity<ItemState>, phase: Phase, window: &mut Window, cx: &mut App) {
    let settled = match phase {
        Phase::Opening => Some(Phase::Open),
        Phase::Closing => Some(Phase::Closed),
        Phase::Open | Phase::Closed => None,
    };
    let transition = settled.map(|settled| {
        let state = state.clone();
        window.spawn(cx, async move |cx| {
            cx.background_executor().timer(DURATION).await;
            state
                .update(cx, |state, cx| {
                    state.phase = settled;
                    cx.notify();
                })
                .ok();
        })
    });
    state.update(cx, |state, _| {
        state.phase = phase;
        state.transition = transition;
    });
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
    fn phase_follows_open() {
        let cases = [
            (Phase::Closed, true, Phase::Opening),
            (Phase::Opening, true, Phase::Opening),
            (Phase::Open, true, Phase::Open),
            (Phase::Closing, true, Phase::Opening),
            (Phase::Closed, false, Phase::Closed),
            (Phase::Opening, false, Phase::Closing),
            (Phase::Open, false, Phase::Closing),
            (Phase::Closing, false, Phase::Closing),
        ];
        for (phase, open, next) in cases {
            assert_eq!(next_phase(phase, open), next, "{phase:?} {open}");
        }
    }

    #[test]
    fn content_height_follows_the_animation() {
        let full = Some(px(80.));
        assert_eq!(animated_height(Phase::Opening, full, 0.), px(0.));
        assert_eq!(animated_height(Phase::Opening, full, 0.5), px(40.));
        assert_eq!(animated_height(Phase::Opening, None, 0.5), px(0.));
        assert_eq!(animated_height(Phase::Closing, full, 0.), px(80.));
        assert_eq!(animated_height(Phase::Closing, full, 1.), px(0.));
        assert_eq!(ease_out(0.), 0.);
        assert_eq!(ease_out(1.), 1.);
        assert!(ease_out(0.5) > 0.5);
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
