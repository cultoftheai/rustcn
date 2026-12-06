//! shadcn `<Trace>`.

use std::{any::Any, panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, Hsla, SharedString, Stateful, StyleRefinement,
    Window, div, prelude::*, px, relative,
};

use crate::{
    icon::{Icon, IconName},
    one_line::fit_line,
    shimmer::Shimmer,
    theme::{ActiveTheme, Theme},
};

/// The group name of a [`TraceCollapsibleTrigger`], so its line follows its hover.
const TRIGGER_GROUP: &str = "trace-collapsible-trigger";

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// The state of the work a line reports. shadcn has no value for "done": it leaves `status` unset.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceStatus {
    #[default]
    Done,
    Running,
    Error,
    Pending,
}

/// A child of a [`TraceLine`].
pub enum TraceLineChild {
    Icon(TraceIcon),
    Title(TraceTitle),
    Description(TraceDescription),
}

/// A child of a [`TraceCollapsible`].
pub enum TraceCollapsibleChild {
    Trigger(TraceCollapsibleTrigger),
    Content(TraceCollapsibleContent),
}

/// A list of rows, 8px apart, each at its own width.
#[derive(IntoElement, Default)]
pub struct Trace {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// One row: icons, a title and a description in 14px muted text. Its id defaults to the call
/// site of [`TraceLine::new`].
#[derive(IntoElement)]
pub struct TraceLine {
    id: ElementId,
    status: TraceStatus,
    on_click: Option<ClickHandler>,
    in_trigger: bool,
    style: StyleRefinement,
    children: Vec<TraceLineChild>,
}

/// A 16px icon slot. Before the title it names the action; after it, it is the indicator.
#[derive(IntoElement, Default)]
pub struct TraceIcon {
    after_title: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The title of a line, on one line. It truncates with an ellipsis. A title made of text
/// shimmers while its line is [`TraceStatus::Running`].
#[derive(IntoElement, Default)]
pub struct TraceTitle {
    id: Option<ElementId>,
    running: bool,
    text: Vec<SharedString>,
    has_element: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// Secondary text after the title, such as a count or a duration. It does not truncate.
#[derive(IntoElement, Default)]
pub struct TraceDescription {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A row that expands. A plain div: it holds no state. Keep `open` in your view; the
/// collapsible passes it to its trigger and its content.
#[derive(IntoElement, Default)]
pub struct TraceCollapsible {
    open: bool,
    on_open_change: Option<OpenChangeHandler>,
    style: StyleRefinement,
    children: Vec<TraceCollapsibleChild>,
}

/// The clickable row that opens and closes a [`TraceCollapsible`]: its line, then a chevron.
/// Its id defaults to the call site of [`TraceCollapsibleTrigger::new`].
#[derive(IntoElement)]
pub struct TraceCollapsibleTrigger {
    id: ElementId,
    open: bool,
    on_open_change: Option<OpenChangeHandler>,
    line: Option<Box<TraceLine>>,
    style: StyleRefinement,
}

/// The detail of a row, shown under the line while open. While closed it takes no space.
#[derive(IntoElement, Default)]
pub struct TraceCollapsibleContent {
    open: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(
    Trace,
    TraceLine,
    TraceIcon,
    TraceTitle,
    TraceDescription,
    TraceCollapsible,
    TraceCollapsibleTrigger,
    TraceCollapsibleContent,
);
impl_parent_element!(Trace, TraceIcon, TraceDescription, TraceCollapsibleContent);

impl ParentElement for TraceTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.has_element = true;
        self.children.extend(elements);
    }
}

impl From<TraceIcon> for TraceLineChild {
    fn from(icon: TraceIcon) -> Self {
        Self::Icon(icon)
    }
}

impl From<TraceTitle> for TraceLineChild {
    fn from(title: TraceTitle) -> Self {
        Self::Title(title)
    }
}

impl From<TraceDescription> for TraceLineChild {
    fn from(description: TraceDescription) -> Self {
        Self::Description(description)
    }
}

impl From<TraceCollapsibleTrigger> for TraceCollapsibleChild {
    fn from(trigger: TraceCollapsibleTrigger) -> Self {
        Self::Trigger(trigger)
    }
}

impl From<TraceCollapsibleContent> for TraceCollapsibleChild {
    fn from(content: TraceCollapsibleContent) -> Self {
        Self::Content(content)
    }
}

impl Default for TraceLine {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Default for TraceCollapsibleTrigger {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Trace {
    /// Creates an empty trace.
    pub fn new() -> Self {
        Self::default()
    }
}

impl TraceLine {
    /// Creates an empty line of done work, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            status: TraceStatus::default(),
            on_click: None,
            in_trigger: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the state of the work the line reports.
    pub fn status(mut self, status: TraceStatus) -> Self {
        self.status = status;
        self
    }

    /// Makes the line clickable: a pointing hand, the foreground color on hover, and the
    /// handler on click. Ignored inside a [`TraceCollapsibleTrigger`], which takes the click.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    /// Adds an icon, a title or a description.
    pub fn child(mut self, child: impl Into<TraceLineChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds icons, titles or descriptions.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<TraceLineChild>>,
    ) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl TraceIcon {
    /// Creates an empty icon slot.
    pub fn new() -> Self {
        Self::default()
    }
}

impl TraceTitle {
    /// Creates an empty title.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a child. A text child (`&'static str`, `String` or `SharedString`) is also kept
    /// as text, so the title can shimmer while its line runs.
    pub fn child(mut self, child: impl IntoElement + 'static) -> Self {
        match text_of(&child) {
            Some(text) => {
                self.text.push(text);
                self.children.push(child.into_any_element());
            }
            None => self.extend([child.into_any_element()]),
        }
        self
    }

    /// The text of the title while its line runs and it holds only text.
    fn shimmer_text(&self) -> Option<SharedString> {
        (self.running && !self.has_element && !self.text.is_empty())
            .then(|| self.text.concat().into())
    }
}

impl TraceDescription {
    /// Creates an empty description.
    pub fn new() -> Self {
        Self::default()
    }
}

impl TraceCollapsible {
    /// Creates a closed collapsible row.
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the row.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the handler called when the trigger is clicked, with the opposite of
    /// [`TraceCollapsible::open`]. Store the value and pass it back to `open`.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Adds the trigger or the content.
    pub fn child(mut self, child: impl Into<TraceCollapsibleChild>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Adds triggers or contents.
    pub fn children(
        mut self,
        children: impl IntoIterator<Item = impl Into<TraceCollapsibleChild>>,
    ) -> Self {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }
}

impl TraceCollapsibleTrigger {
    /// Creates a trigger without a line, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            open: false,
            on_open_change: None,
            line: None,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the element id.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the line of the trigger. A second call replaces it.
    pub fn child(mut self, line: TraceLine) -> Self {
        self.line = Some(Box::new(line));
        self
    }
}

impl TraceCollapsibleContent {
    /// Creates empty content.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for Trace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div()
            .flex()
            .flex_col()
            .items_start()
            .w_full()
            .min_w_0()
            .gap_2();
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for TraceLine {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = line_colors(self.status, cx.theme());
        let line_id = self.id.clone();
        let mut root = interactive(
            line_base(self.id, colors, cx.theme()),
            colors,
            self.in_trigger,
            self.on_click,
        );
        root.style().refine(&self.style);
        root.children(line_children(&line_id, self.status, self.children))
    }
}

impl RenderOnce for TraceIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div()
            .flex()
            .flex_none()
            .size_4()
            .items_center()
            .justify_center()
            .when(self.after_title, |root| root.ml(px(-4.)));
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for TraceTitle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let children = match (self.shimmer_text(), &self.id) {
            (Some(text), Some(id)) => vec![shimmer(id, text)],
            _ => self.children,
        };
        let mut root = match self.id {
            Some(id) => fit_line(id, children, px(20.), window, cx),
            None => div().min_w_0().truncate().children(children),
        };
        root.style().refine(&self.style);
        root
    }
}

impl RenderOnce for TraceDescription {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div().flex_none().text_color(description_color(cx.theme()));
        root.style().refine(&self.style);
        root.children(self.children)
    }
}

impl RenderOnce for TraceCollapsible {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let open = self.open;
        let handler = self.on_open_change;
        let mut root = div().flex().flex_col().items_start().w_full().min_w_0();
        root.style().refine(&self.style);
        root.children(
            self.children
                .into_iter()
                .map(|child| child.with_state(open, handler.clone())),
        )
    }
}

impl RenderOnce for TraceCollapsibleTrigger {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let status = self
            .line
            .as_ref()
            .map_or_else(TraceStatus::default, |line| line.status);
        let colors = trigger_colors(status, cx.theme());
        let open = self.open;
        let mut root = trigger_base(self.id, colors, cx.theme());
        root.style().refine(&self.style);
        root.when_some(self.on_open_change, |root, handler| {
            root.on_click(move |_, window, cx| handler(!open, window, cx))
        })
        .when_some(self.line, |root, line| root.child(line.in_trigger()))
        .child(TraceIcon::new().child(Icon::new(chevron(open))))
    }
}

impl RenderOnce for TraceCollapsibleContent {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let outer = div().w_full().min_w_0().overflow_hidden();
        if !self.open {
            return outer.hidden();
        }
        let mut inner = content_inner(cx.theme());
        inner.style().refine(&self.style);
        outer.child(inner.children(self.children))
    }
}

impl TraceLine {
    /// Marks the line as the line of a trigger: it follows the trigger hover and takes no click.
    fn in_trigger(mut self) -> Self {
        self.in_trigger = true;
        self
    }
}

impl TraceLineChild {
    /// The element of the child. An icon after a title sits 4px closer to it. A title gets
    /// `id`, which keeps the widths that cut it with an ellipsis, and shimmers when `running`.
    fn into_element(self, after_title: bool, running: bool, id: ElementId) -> AnyElement {
        match self {
            Self::Icon(mut icon) => {
                icon.after_title = after_title;
                icon.into_any_element()
            }
            Self::Title(mut title) => {
                title.id = Some(id);
                title.running = running;
                title.into_any_element()
            }
            Self::Description(description) => description.into_any_element(),
        }
    }
}

impl TraceCollapsibleChild {
    /// The element of the child, with the open state and the handler of its collapsible.
    fn with_state(self, open: bool, handler: Option<OpenChangeHandler>) -> AnyElement {
        match self {
            Self::Trigger(mut trigger) => {
                trigger.open = open;
                trigger.on_open_change = handler;
                trigger.into_any_element()
            }
            Self::Content(mut content) => {
                content.open = open;
                content.into_any_element()
            }
        }
    }
}

/// The colors of a line: its text, its text under the mouse, and its opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
struct LineColors {
    text: Hsla,
    hover: Hsla,
    opacity: f32,
}

/// The colors of a trigger and its chevron: the text, and the text under the mouse.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TriggerColors {
    text: Hsla,
    hover: Hsla,
}

/// The colors of a line of the given status.
fn line_colors(status: TraceStatus, theme: &Theme) -> LineColors {
    match status {
        TraceStatus::Done | TraceStatus::Running => LineColors {
            text: theme.muted_foreground,
            hover: theme.foreground,
            opacity: 1.,
        },
        TraceStatus::Error => LineColors {
            text: theme.destructive,
            hover: theme.destructive,
            opacity: 1.,
        },
        TraceStatus::Pending => LineColors {
            text: theme.muted_foreground,
            hover: theme.foreground,
            opacity: 0.6,
        },
    }
}

/// The colors of a trigger whose line has the given status.
fn trigger_colors(status: TraceStatus, theme: &Theme) -> TriggerColors {
    match status {
        TraceStatus::Error => TriggerColors {
            text: theme.destructive,
            hover: theme.destructive,
        },
        _ => TriggerColors {
            text: theme.muted_foreground,
            hover: theme.foreground,
        },
    }
}

/// The text color of a description: the muted color at 70%.
fn description_color(theme: &Theme) -> Hsla {
    theme.muted_foreground.opacity(0.7)
}

/// The chevron of a trigger: right while closed, down while open.
fn chevron(open: bool) -> IconName {
    if open {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    }
}

/// The row of a line: 14px text in its status color, 8px between its parts.
fn line_base(id: ElementId, colors: LineColors, theme: &Theme) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .max_w_full()
        .min_w_0()
        .text_size(theme.text_sm)
        .line_height(px(20.))
        .text_color(colors.text)
        .opacity(colors.opacity)
}

/// The hover color of a line inside a trigger, or the pointer, hover color and handler of a
/// clickable line.
fn interactive(
    root: Stateful<Div>,
    colors: LineColors,
    in_trigger: bool,
    on_click: Option<ClickHandler>,
) -> Stateful<Div> {
    let hover = colors.hover;
    if in_trigger {
        return root.group_hover(TRIGGER_GROUP, move |style| style.text_color(hover));
    }
    root.when_some(on_click, |root, handler| {
        root.cursor_pointer()
            .hover(move |style| style.text_color(hover))
            .on_click(handler)
    })
}

/// The children of a line, with each icon that follows a title marked, each title told whether
/// the line runs, and each child identified within the line `line_id`.
fn line_children(
    line_id: &ElementId,
    status: TraceStatus,
    children: Vec<TraceLineChild>,
) -> Vec<AnyElement> {
    let running = status == TraceStatus::Running;
    let mut after_title = false;
    children
        .into_iter()
        .enumerate()
        .map(|(ix, child)| {
            let is_title = matches!(child, TraceLineChild::Title(_));
            let id = ElementId::NamedChild(Box::new(line_id.clone()), format!("child-{ix}").into());
            let element = child.into_element(after_title, running, id);
            after_title |= is_title;
            element
        })
        .collect()
}

/// The text of a child, when it is a `&'static str`, a `String` or a `SharedString`.
fn text_of(child: &dyn Any) -> Option<SharedString> {
    child
        .downcast_ref::<&'static str>()
        .map(|text| SharedString::from(*text))
        .or_else(|| {
            child
                .downcast_ref::<String>()
                .map(|text| text.clone().into())
        })
        .or_else(|| child.downcast_ref::<SharedString>().cloned())
}

/// The shimmering text of the title `id`.
fn shimmer(id: &ElementId, text: SharedString) -> AnyElement {
    Shimmer::new(text)
        .id(ElementId::NamedChild(
            Box::new(id.clone()),
            "shimmer".into(),
        ))
        .into_any_element()
}

/// The row of a trigger: its line and the chevron, 4px apart, in the trigger colors.
fn trigger_base(id: ElementId, colors: TriggerColors, theme: &Theme) -> Stateful<Div> {
    let hover = colors.hover;
    div()
        .id(id)
        .group(TRIGGER_GROUP)
        .flex()
        .items_center()
        .gap_1()
        .max_w_full()
        .min_w_0()
        .rounded(theme.radius_md)
        .cursor_pointer()
        .text_color(colors.text)
        .hover(move |style| style.text_color(hover))
}

/// The inner box of the content: indented under the icon, with a left border.
fn content_inner(theme: &Theme) -> Div {
    div()
        .min_w_0()
        .mt_2()
        .mb_1()
        .ml(px(7.))
        .border_l_1()
        .border_color(theme.border)
        .pr_1()
        .pl_4()
        .line_height(relative(1.625))
        .text_color(theme.muted_foreground)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_colors_follow_status() {
        for theme in [Theme::light(), Theme::dark()] {
            let muted = (theme.muted_foreground, theme.foreground);
            let cases = [
                (TraceStatus::Done, muted, 1.),
                (TraceStatus::Running, muted, 1.),
                (
                    TraceStatus::Error,
                    (theme.destructive, theme.destructive),
                    1.,
                ),
                (TraceStatus::Pending, muted, 0.6),
            ];
            for (status, (text, hover), opacity) in cases {
                let colors = line_colors(status, &theme);
                assert_eq!(
                    colors,
                    LineColors {
                        text,
                        hover,
                        opacity
                    },
                    "{status:?}"
                );
            }
        }
    }

    #[test]
    fn trigger_colors_follow_line_status() {
        for theme in [Theme::light(), Theme::dark()] {
            let muted = TriggerColors {
                text: theme.muted_foreground,
                hover: theme.foreground,
            };
            let cases = [
                (TraceStatus::Done, muted),
                (TraceStatus::Running, muted),
                (
                    TraceStatus::Error,
                    TriggerColors {
                        text: theme.destructive,
                        hover: theme.destructive,
                    },
                ),
                (TraceStatus::Pending, muted),
            ];
            for (status, expected) in cases {
                assert_eq!(trigger_colors(status, &theme), expected, "{status:?}");
            }
        }
    }

    #[test]
    fn description_color_is_muted_at_70_percent() {
        for theme in [Theme::light(), Theme::dark()] {
            assert_eq!(
                description_color(&theme),
                theme.muted_foreground.opacity(0.7)
            );
        }
    }

    #[test]
    fn chevron_points_down_when_open() {
        assert_eq!(chevron(false), IconName::ChevronRight);
        assert_eq!(chevron(true), IconName::ChevronDown);
    }

    #[test]
    fn setters_store_values() {
        let trace = Trace::new().child("Row");
        assert_eq!(trace.children.len(), 1);

        let line = TraceLine::new()
            .id("line")
            .status(TraceStatus::Error)
            .on_click(|_, _, _| {})
            .child(TraceIcon::new().child("i"))
            .children([TraceTitle::new().child("Ran pnpm test")])
            .child(TraceDescription::new().child("14s"));
        assert_eq!(line.id, ElementId::Name("line".into()));
        assert_eq!(line.status, TraceStatus::Error);
        assert!(line.on_click.is_some());
        assert!(matches!(line.children[0], TraceLineChild::Icon(_)));
        assert!(matches!(line.children[1], TraceLineChild::Title(_)));
        assert!(matches!(line.children[2], TraceLineChild::Description(_)));

        let collapsible = TraceCollapsible::new()
            .open(true)
            .on_open_change(|_, _, _| {})
            .child(
                TraceCollapsibleTrigger::new()
                    .id("trigger")
                    .child(TraceLine::new()),
            )
            .children([TraceCollapsibleContent::new().child("v24.18.0")]);
        assert!(collapsible.open);
        assert!(collapsible.on_open_change.is_some());
        let TraceCollapsibleChild::Trigger(trigger) = &collapsible.children[0] else {
            panic!("the first child is not the trigger");
        };
        assert_eq!(trigger.id, ElementId::Name("trigger".into()));
        assert!(trigger.line.is_some());
        let TraceCollapsibleChild::Content(content) = &collapsible.children[1] else {
            panic!("the second child is not the content");
        };
        assert_eq!(content.children.len(), 1);
    }

    #[test]
    fn running_title_of_text_shimmers() {
        let running = |title: TraceTitle| TraceTitle {
            running: true,
            ..title
        };
        let title = running(
            TraceTitle::new()
                .child("Running ")
                .child(String::from("pnpm")),
        );
        assert_eq!(title.shimmer_text(), Some("Running pnpm".into()));
        assert_eq!(title.children.len(), 2);
        assert_eq!(TraceTitle::new().child("Ran pnpm").shimmer_text(), None);
        let with_element = running(TraceTitle::new().child("Running").child(div()));
        assert_eq!(with_element.shimmer_text(), None);
        let extended = running(TraceTitle::new().child("Running").children([div()]));
        assert_eq!(extended.shimmer_text(), None);
        assert_eq!(running(TraceTitle::new()).shimmer_text(), None);
    }

    #[test]
    fn trigger_child_replaces_the_line() {
        let trigger = TraceCollapsibleTrigger::new()
            .child(TraceLine::new())
            .child(TraceLine::new().status(TraceStatus::Error));
        assert_eq!(
            trigger.line.map(|line| line.status),
            Some(TraceStatus::Error)
        );
    }

    #[test]
    fn defaults() {
        let line = TraceLine::default();
        assert_eq!(line.status, TraceStatus::Done);
        assert!(line.on_click.is_none());
        assert!(!line.in_trigger);
        assert!(line.children.is_empty());

        let collapsible = TraceCollapsible::default();
        assert!(!collapsible.open);
        assert!(collapsible.on_open_change.is_none());

        let trigger = TraceCollapsibleTrigger::default();
        assert!(!trigger.open);
        assert!(trigger.on_open_change.is_none());
        assert!(trigger.line.is_none());
        assert!(!TraceCollapsibleContent::default().open);
        assert!(!TraceIcon::default().after_title);

        assert_ne!(TraceLine::new().id, TraceLine::new().id);
        assert_ne!(
            TraceCollapsibleTrigger::new().id,
            TraceCollapsibleTrigger::new().id
        );
    }
}
