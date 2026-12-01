//! shadcn `<Accordion>`.

use std::{
    cell::Cell,
    panic::Location,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Div, ElementId, Entity, FontWeight, Pixels, SharedString, Stateful,
    StyleRefinement, Task, Window, div, prelude::*, px, transparent_black,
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

/// The share of its full height that an item's content shows: it moves from `from` to `to`
/// over [`DURATION`] with an ease-out curve.
#[derive(Clone, Copy, Debug)]
struct Motion {
    from: f32,
    to: f32,
    started: Instant,
}

impl Motion {
    fn at_rest(open: bool) -> Self {
        let fraction = if open { 1. } else { 0. };
        Self {
            from: fraction,
            to: fraction,
            started: Instant::now(),
        }
    }

    fn fraction(&self) -> f32 {
        fraction(self.from, self.to, self.started.elapsed())
    }
}

/// The share shown `elapsed` after a motion from `from` to `to` started.
fn fraction(from: f32, to: f32, elapsed: Duration) -> f32 {
    let progress = (elapsed.as_secs_f32() / DURATION.as_secs_f32()).min(1.);
    from + (to - from) * ease_out(progress)
}

/// CSS `ease-out`: fast at the start, slow at the end.
fn ease_out(progress: f32) -> f32 {
    1. - (1. - progress).powi(2)
}

/// State of one item, kept while the accordion is in the element tree.
struct ItemState {
    phase: Phase,
    motion: Motion,
    height: Rc<Cell<Option<Pixels>>>,
    transition: Option<Task<()>>,
}

/// The content area of one item in its current phase.
struct Panel {
    phase: Phase,
    fraction: f32,
    height: Rc<Cell<Option<Pixels>>>,
}

impl Panel {
    /// Reads the item state, moves it to the phase that follows `open` and asks for the next
    /// frame while the content moves.
    fn sync(
        accordion: &ElementId,
        value: &SharedString,
        open: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let key = ElementId::NamedChild(Box::new(accordion.clone()), value.clone());
        let state = window.use_keyed_state(key, cx, |_, _| ItemState {
            phase: if open { Phase::Open } else { Phase::Closed },
            motion: Motion::at_rest(open),
            height: Rc::default(),
            transition: None,
        });
        let current = state.read(cx).phase;
        let phase = next_phase(current, open);
        if phase != current {
            enter(&state, phase, window, cx);
        }
        if matches!(phase, Phase::Opening | Phase::Closing) {
            window.request_animation_frame();
        }
        let state = state.read(cx);
        Self {
            phase,
            fraction: match phase {
                Phase::Open => 1.,
                Phase::Closed => 0.,
                Phase::Opening | Phase::Closing => state.motion.fraction(),
            },
            height: state.height.clone(),
        }
    }

    /// The content in a wrapper of explicit height: its share of the full height while it
    /// unfolds or folds, and the full height once open. A height that does not depend on the
    /// text lets the parents of the accordion measure it right. When the measured height
    /// changes, the next frame uses it.
    fn render(self, content: Div) -> Option<AnyElement> {
        if self.phase == Phase::Closed {
            return None;
        }
        let height = match self.height.get() {
            Some(full) => Some(full * self.fraction),
            None if self.phase == Phase::Open => None,
            None => Some(px(0.)),
        };
        let measured = self.height;
        Some(
            div()
                .flex()
                .flex_col()
                .overflow_hidden()
                .when_some(height, |wrapper, height| wrapper.h(height))
                .on_children_prepainted(move |bounds, window, _| {
                    let Some(bounds) = bounds.first() else {
                        return;
                    };
                    if height_changed(measured.get(), bounds.size.height) {
                        measured.set(Some(bounds.size.height));
                        window.request_animation_frame();
                    }
                })
                .child(content.flex_none())
                .into_any_element(),
        )
    }
}

/// Whether the content height moved by a pixel or more. Smaller differences come from pixel
/// snapping, and following them would redraw forever.
fn height_changed(stored: Option<Pixels>, measured: Pixels) -> bool {
    stored.is_none_or(|stored| (stored - measured).abs() >= px(1.))
}

/// Stores `phase`. A transition starts its motion from the share shown now, so a click during
/// a motion reverses it smoothly, and a timer settles it after [`DURATION`].
fn enter(state: &Entity<ItemState>, phase: Phase, window: &mut Window, cx: &mut App) {
    let (to, settled) = match phase {
        Phase::Opening => (1., Phase::Open),
        Phase::Closing => (0., Phase::Closed),
        Phase::Open | Phase::Closed => return,
    };
    let transition = {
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
    };
    state.update(cx, |state, _| {
        state.motion = Motion {
            from: state.motion.fraction(),
            to,
            started: Instant::now(),
        };
        state.phase = phase;
        state.transition = Some(transition);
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
    fn shown_fraction_eases_from_start_to_end() {
        let ms = Duration::from_millis;
        assert_eq!(fraction(0., 1., ms(0)), 0.);
        assert_eq!(fraction(0., 1., ms(100)), 0.75);
        assert_eq!(fraction(0., 1., ms(200)), 1.);
        assert_eq!(fraction(0., 1., ms(500)), 1.);
        assert_eq!(fraction(1., 0., ms(100)), 0.25);
        assert_eq!(fraction(0.4, 0., ms(0)), 0.4);
        assert_eq!(fraction(0.4, 0., ms(200)), 0.);
    }

    #[test]
    fn snapping_does_not_change_the_height() {
        assert!(height_changed(None, px(55.5)));
        assert!(!height_changed(Some(px(55.5)), px(56.)));
        assert!(height_changed(Some(px(55.5)), px(78.)));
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
