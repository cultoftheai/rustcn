//! shadcn `<Questionnaire>`: a multi-step questionnaire with single-choice, multiple-choice,
//! freeform and skippable questions.

use std::{panic::Location, rc::Rc};

use gpui::{
    AlignSelf, AnyElement, App, Div, ElementId, Entity, FocusHandle, FontWeight, Hsla,
    KeyDownEvent, Keystroke, MouseButton, SharedString, Stateful, StyleRefinement, Window, div,
    prelude::*, px, relative, transparent_black,
};

use crate::{
    components::{
        button::{Button, ButtonSize, ButtonVariant},
        input::Input,
    },
    icon::{Icon, IconName},
    theme::{ActiveTheme, Theme, ThemeMode},
};

mod enter;
mod scope;
mod state;

use scope::{Scope, Scoped, current_scope};
use state::{Confirmation, NavAction, visible};
pub use state::{
    QuestionnaireAnswers, QuestionnaireEvent, QuestionnaireItemDefinition, QuestionnaireItemStatus,
    QuestionnaireState,
};

/// Which keys select the fixed answers of the active item (shadcn `shortcuts`).
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionnaireShortcuts {
    #[default]
    None,
    Letters,
    Numbers,
}

pub(crate) type SubmitHandler = dyn Fn(&QuestionnaireAnswers, &mut Window, &mut App);

type ProgressContent = Box<dyn Fn(usize, usize) -> AnyElement>;

/// A multi-step questionnaire. It takes the ordered item definitions in
/// [`Questionnaire::items`] and holds its parts in any layout: they find it while they render.
/// Without [`Questionnaire::state`] it keeps its own state, keyed by its id, which defaults to the
/// call site of [`Questionnaire::new`].
#[derive(IntoElement)]
pub struct Questionnaire {
    id: ElementId,
    state: Option<Entity<QuestionnaireState>>,
    items: Vec<QuestionnaireItemDefinition>,
    default_item: Option<SharedString>,
    shortcuts: QuestionnaireShortcuts,
    on_submit: Option<Rc<SubmitHandler>>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// "Question 2 of 3": the position of the active item among the enabled items.
#[derive(IntoElement, Default)]
pub struct QuestionnaireProgress {
    content: Option<ProgressContent>,
    style: StyleRefinement,
}

/// One step of a [`Questionnaire`], linked to its definition by its name. Only the active item
/// renders its title, description and children.
#[derive(IntoElement, Default)]
pub struct QuestionnaireItem {
    name: SharedString,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    invalid: bool,
    animated: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The column of the answers of an item, 8px apart.
#[derive(IntoElement, Default)]
pub struct QuestionnaireChoices {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A fixed answer of an item: a radio button (or a checkbox in a multiple item), its label,
/// the children, and its shortcut key. A click checks it.
#[derive(IntoElement, Default)]
pub struct QuestionnaireChoice {
    value: SharedString,
    description: Option<AnyElement>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// A text field for a freeform answer of its item.
#[derive(IntoElement)]
pub struct QuestionnaireInput {
    id: ElementId,
    placeholder: SharedString,
    style: StyleRefinement,
}

/// The error of its item, shown while the item is invalid. The children replace the default
/// message.
#[derive(IntoElement, Default)]
pub struct QuestionnaireError {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

/// The row of the navigation actions, packed to the end.
#[derive(IntoElement, Default)]
pub struct QuestionnaireActions {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl_styled!(
    Questionnaire,
    QuestionnaireProgress,
    QuestionnaireItem,
    QuestionnaireChoices,
    QuestionnaireChoice,
    QuestionnaireInput,
    QuestionnaireError,
    QuestionnaireActions,
);
impl_parent_element!(
    Questionnaire,
    QuestionnaireItem,
    QuestionnaireChoices,
    QuestionnaireChoice,
    QuestionnaireError,
    QuestionnaireActions,
);

/// Defines a navigation action: a [`Button`] with a default label and variant, shown only
/// where the action applies.
macro_rules! nav_action {
    ($(#[$doc:meta])* $name:ident, $action:expr, $label:literal, $variant:expr) => {
        $(#[$doc])*
        #[derive(IntoElement)]
        pub struct $name {
            id: ElementId,
            variant: ButtonVariant,
            size: ButtonSize,
            disabled: bool,
            style: StyleRefinement,
            children: Vec<AnyElement>,
        }

        impl_styled!($name);
        impl_parent_element!($name);

        impl Default for $name {
            #[track_caller]
            fn default() -> Self {
                Self::new()
            }
        }

        impl $name {
            #[doc = concat!("A medium button labelled \"", $label, "\", identified by its call site.")]
            #[track_caller]
            pub fn new() -> Self {
                Self {
                    id: ElementId::CodeLocation(*Location::caller()),
                    variant: $variant,
                    size: ButtonSize::default(),
                    disabled: false,
                    style: StyleRefinement::default(),
                    children: Vec::new(),
                }
            }

            /// Overrides the element id.
            pub fn id(mut self, id: impl Into<ElementId>) -> Self {
                self.id = id.into();
                self
            }

            /// Sets the visual style of the button.
            pub fn variant(mut self, variant: ButtonVariant) -> Self {
                self.variant = variant;
                self
            }

            /// Sets the size of the button.
            pub fn size(mut self, size: ButtonSize) -> Self {
                self.size = size;
                self
            }

            /// Disables the button: muted look and no click handling.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.disabled = disabled;
                self
            }
        }

        impl RenderOnce for $name {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
                let button = Button::new()
                    .id(self.id)
                    .variant(self.variant)
                    .size(self.size)
                    .disabled(self.disabled);
                let label = if self.children.is_empty() {
                    vec![$label.into_any_element()]
                } else {
                    self.children
                };
                nav_button($action, button, &self.style, label, cx)
            }
        }
    };
}

nav_action!(
    /// Moves to the previous item. Hidden on the first item.
    QuestionnairePrevious,
    NavAction::Previous,
    "Previous",
    ButtonVariant::Outline
);
nav_action!(
    /// Skips the active optional item. Hidden on a required item.
    QuestionnaireSkip,
    NavAction::Skip,
    "Skip",
    ButtonVariant::Outline
);
nav_action!(
    /// Validates the active item and moves to the next one. Hidden on the last item.
    QuestionnaireNext,
    NavAction::Next,
    "Next",
    ButtonVariant::Primary
);
nav_action!(
    /// Validates every item and calls `on_submit` of the questionnaire. Shown on the last item.
    QuestionnaireSubmit,
    NavAction::Submit,
    "Submit",
    ButtonVariant::Primary
);

impl Default for Questionnaire {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Questionnaire {
    /// An empty questionnaire without items and without shortcuts, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            state: None,
            items: Vec::new(),
            default_item: None,
            shortcuts: QuestionnaireShortcuts::default(),
            on_submit: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Overrides the element id, which also keys the state of a questionnaire without state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// The state that holds the active item and the answers, owned by your view.
    pub fn state(mut self, state: &Entity<QuestionnaireState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// The ordered item definitions.
    pub fn items(mut self, items: impl IntoIterator<Item = QuestionnaireItemDefinition>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// The item active at first and after a reset, when it is enabled.
    pub fn default_item(mut self, item: impl Into<SharedString>) -> Self {
        self.default_item = Some(item.into());
        self
    }

    /// Gives each fixed answer of an item a letter or a number key.
    pub fn shortcuts(mut self, shortcuts: QuestionnaireShortcuts) -> Self {
        self.shortcuts = shortcuts;
        self
    }

    /// Sets the handler called with the answers when every item is valid on submit.
    pub fn on_submit(
        mut self,
        handler: impl Fn(&QuestionnaireAnswers, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }
}

impl QuestionnaireProgress {
    /// The default progress text.
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces the default text; called with the 1-based position and the total.
    pub fn content(mut self, content: impl Fn(usize, usize) -> AnyElement + 'static) -> Self {
        self.content = Some(Box::new(content));
        self
    }
}

impl QuestionnaireItem {
    /// An item without name, title or description.
    pub fn new() -> Self {
        Self::default()
    }

    /// The name of its definition in [`Questionnaire::items`].
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// The question (shadcn `QuestionnaireTitle`).
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// The muted text below the question (shadcn `QuestionnaireDescription`).
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    /// Shows the item invalid and blocks Next and Submit on it, for your own validation.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Fades the item in and slides it up 8px over 300ms each time it becomes active, like
    /// `animate-in fade-in-0 slide-in-from-bottom-2 duration-300`.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
}

impl QuestionnaireChoices {
    /// An empty column of answers.
    pub fn new() -> Self {
        Self::default()
    }
}

impl QuestionnaireChoice {
    /// A choice with an empty value and no label.
    pub fn new() -> Self {
        Self::default()
    }

    /// The value the choice adds to the answers of its item.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// The muted text below the label (shadcn `QuestionnaireChoiceDescription`).
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }
}

impl Default for QuestionnaireInput {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl QuestionnaireInput {
    /// An empty text field, identified by its call site.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            placeholder: SharedString::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The text shown in the muted color while the field is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
}

impl QuestionnaireError {
    /// The default error message of the item.
    pub fn new() -> Self {
        Self::default()
    }
}

impl QuestionnaireActions {
    /// An empty row of actions.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RenderOnce for Questionnaire {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.resolve_state(window, cx);
        let handle = state.read(cx).focus_handle().clone();
        let scope = Scope {
            state,
            shortcuts: self.shortcuts,
            on_submit: self.on_submit,
            item: None,
        };
        let mut root = frame(self.id, &handle);
        root.style().refine(&self.style);
        keyboard(focus_on_press(root, handle), scope.clone()).children(
            self.children
                .into_iter()
                .map(|child| Scoped::new(scope.clone(), child)),
        )
    }
}

impl Questionnaire {
    /// The state passed with [`Questionnaire::state`], or else the one kept for this id, with the
    /// definitions and the default item of this render.
    fn resolve_state(&self, window: &mut Window, cx: &mut App) -> Entity<QuestionnaireState> {
        let state = self.state.clone().unwrap_or_else(|| {
            window.use_keyed_state(self.id.clone(), cx, |_, cx| QuestionnaireState::new(cx))
        });
        let (items, default_item) = (self.items.clone(), self.default_item.clone());
        state.update(cx, |state, _| {
            state.record(|flow| flow.sync(items, default_item))
        });
        state
    }
}

impl RenderOnce for QuestionnaireProgress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(scope) = current_scope(cx) else {
            return hidden();
        };
        let (current, total) = scope.state.read(cx).flow().progress();
        let mut progress = progress_box(cx.theme());
        progress.style().refine(&self.style);
        let text = (total > 0).then(|| match self.content {
            Some(content) => content(current, total),
            None => format!("Question {current} of {total}").into_any_element(),
        });
        progress.children(text).into_any_element()
    }
}

impl RenderOnce for QuestionnaireItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(scope) = current_scope(cx) else {
            return hidden();
        };
        let (name, invalid) = (self.name.clone(), self.invalid);
        let active = scope.state.update(cx, |state, _| {
            state.record(|flow| {
                flow.begin_item(&name, invalid);
                flow.is_active(&name)
            })
        });
        if !active {
            return hidden();
        }
        let theme = cx.theme();
        let mut item = div().flex().flex_col().gap_4().min_w_0();
        item.style().refine(&self.style);
        let id = ElementId::Name(self.name.clone());
        let scope = scope.with_item(self.name);
        let item = item
            .children(header(self.title, self.description, theme))
            .children(
                self.children
                    .into_iter()
                    .map(|child| Scoped::new(scope.clone(), child)),
            );
        if self.animated {
            enter::enter(item, id).into_any_element()
        } else {
            item.into_any_element()
        }
    }
}

impl RenderOnce for QuestionnaireChoices {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut choices = div().flex().flex_col().min_w_0().gap_2();
        choices.style().refine(&self.style);
        choices.children(self.children)
    }
}

impl RenderOnce for QuestionnaireChoice {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some((scope, item)) = item_scope(cx) else {
            return hidden();
        };
        let value = self.value.clone();
        let (index, checked, multiple, invalid) = scope.state.update(cx, |state, _| {
            state.record(|flow| {
                (
                    flow.register_choice(&item, &value),
                    flow.is_checked(&item, &value),
                    flow.is_multiple(&item),
                    flow.is_invalid(&item),
                )
            })
        });
        let theme = cx.theme();
        let has_description = self.description.is_some();
        let mut row = choice_row(&value, &choice_colors(checked, invalid, theme), theme);
        row.style().refine(&self.style);
        row.on_click(choose_on_click(&scope, item, value))
            .child(indicator(multiple, checked, has_description, theme))
            .child(choice_label(self.children, self.description, theme))
            .children(
                shortcut_label(scope.shortcuts, index)
                    .map(|label| shortcut_badge(label, has_description, theme)),
            )
            .into_any_element()
    }
}

impl RenderOnce for QuestionnaireInput {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some((scope, item)) = item_scope(cx) else {
            return hidden();
        };
        let input = scope.state.update(cx, |state, cx| state.input(&item, cx));
        let invalid = scope.state.read(cx).flow().is_invalid(&item);
        let mut field = Input::new()
            .id(self.id)
            .state(&input)
            .placeholder(self.placeholder)
            .invalid(invalid);
        field.style().refine(&self.style);
        div()
            .relative()
            .min_w_0()
            .w_full()
            .child(field)
            .into_any_element()
    }
}

impl RenderOnce for QuestionnaireError {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some((scope, item)) = item_scope(cx) else {
            return hidden();
        };
        let flow = scope.state.read(cx).flow();
        if !flow.is_invalid(&item) {
            return hidden();
        }
        let message = error_message(flow.is_required(&item));
        let theme = cx.theme();
        let mut error = div()
            .mt_2()
            .text_size(theme.text_sm)
            .line_height(px(20.))
            .text_color(theme.destructive);
        error.style().refine(&self.style);
        if self.children.is_empty() {
            error.child(message).into_any_element()
        } else {
            error.children(self.children).into_any_element()
        }
    }
}

impl RenderOnce for QuestionnaireActions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut actions = div()
            .flex()
            .items_center()
            .justify_end()
            .gap_2()
            .w_full()
            .min_h(px(32.));
        actions.style().refine(&self.style);
        actions.children(self.children)
    }
}

/// A node that takes no space and no gap: what a part renders where it does not show.
fn hidden() -> AnyElement {
    div().hidden().into_any_element()
}

/// The scope and the item of a part that belongs to an item.
fn item_scope(cx: &App) -> Option<(Scope, SharedString)> {
    let scope = current_scope(cx)?;
    let item = scope.item.clone()?;
    Some((scope, item))
}

/// The root: a full-width column whose children are 16px apart, holding the focus.
fn frame(id: ElementId, handle: &FocusHandle) -> Stateful<Div> {
    div()
        .id(id)
        .track_focus(handle)
        .flex()
        .flex_col()
        .w_full()
        .min_w_0()
        .gap_4()
}

/// A mouse down on the root focuses it, unless the focus is already inside it.
fn focus_on_press(root: Stateful<Div>, handle: FocusHandle) -> Stateful<Div> {
    root.on_mouse_down(MouseButton::Left, move |_, window, cx| {
        if !handle.contains_focused(window, cx) {
            window.focus(&handle);
        }
    })
}

/// The keys of the active item: confirm, move, step through the choices, shortcuts.
fn keyboard(root: Stateful<Div>, scope: Scope) -> Stateful<Div> {
    root.on_key_down(move |event: &KeyDownEvent, window, cx| {
        let typing = scope.state.read(cx).is_typing(window, cx);
        let handled = key_command(&event.keystroke, typing, scope.shortcuts)
            .is_some_and(|command| run_key(command, &scope, window, cx));
        if handled {
            cx.stop_propagation();
        }
    })
}

/// What a key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyCommand {
    Confirm { force: bool },
    Previous,
    Next,
    Step { forward: bool },
    Shortcut(usize),
}

/// The command of a key. Enter works while typing; the other keys only while not typing.
fn key_command(
    keystroke: &Keystroke,
    typing: bool,
    shortcuts: QuestionnaireShortcuts,
) -> Option<KeyCommand> {
    let modifiers = &keystroke.modifiers;
    if keystroke.key == "enter" && !modifiers.alt && !modifiers.shift {
        let force = modifiers.platform || modifiers.control;
        return Some(KeyCommand::Confirm { force });
    }
    if typing || modifiers.platform || modifiers.control || modifiers.alt {
        return None;
    }
    match keystroke.key.as_str() {
        "left" => Some(KeyCommand::Previous),
        "right" => Some(KeyCommand::Next),
        "up" => Some(KeyCommand::Step { forward: false }),
        "down" => Some(KeyCommand::Step { forward: true }),
        key => shortcut_index(shortcuts, key).map(KeyCommand::Shortcut),
    }
}

/// Runs a key command and returns whether it did something.
fn run_key(command: KeyCommand, scope: &Scope, window: &mut Window, cx: &mut App) -> bool {
    let state = &scope.state;
    match command {
        KeyCommand::Confirm { force } => {
            match state.update(cx, |state, cx| {
                state.navigate(cx, |flow| flow.confirm(force))
            }) {
                Confirmation::Ignored => false,
                Confirmation::Moved => true,
                Confirmation::Submit => {
                    submit(scope, window, cx);
                    true
                }
            }
        }
        KeyCommand::Previous => {
            state.update(cx, |state, cx| state.navigate(cx, |flow| flow.previous()));
            true
        }
        KeyCommand::Next => {
            let answered = state.read(cx).flow().active().is_some_and(|item| {
                state.read(cx).status(item) != QuestionnaireItemStatus::Unanswered
            });
            if answered {
                state.update(cx, |state, cx| state.navigate(cx, |flow| flow.next()));
            }
            answered
        }
        KeyCommand::Step { forward } => state.update(cx, |state, cx| state.step(forward, cx)),
        KeyCommand::Shortcut(index) => state.update(cx, |state, cx| state.choose_index(index, cx)),
    }
}

/// Validates every item and calls `on_submit` with the answers when they are all valid.
fn submit(scope: &Scope, window: &mut Window, cx: &mut App) {
    let answers = scope
        .state
        .update(cx, |state, cx| state.navigate(cx, |flow| flow.submit()));
    if let (Some(answers), Some(on_submit)) = (answers, scope.on_submit.clone()) {
        on_submit(&answers, window, cx);
    }
}

/// Runs a navigation action after focusing the root.
fn perform(action: NavAction, scope: &Scope, window: &mut Window, cx: &mut App) {
    let state = &scope.state;
    window.focus(state.read(cx).focus_handle());
    match action {
        NavAction::Previous => {
            state.update(cx, |state, cx| state.navigate(cx, |flow| flow.previous()))
        }
        NavAction::Next => state.update(cx, |state, cx| state.navigate(cx, |flow| flow.next())),
        NavAction::Skip => {
            if state.update(cx, |state, cx| state.navigate(cx, |flow| flow.skip())) {
                submit(scope, window, cx);
            }
        }
        NavAction::Submit => submit(scope, window, cx),
    }
}

/// The button of a navigation action where it applies, else a hidden node.
fn nav_button(
    action: NavAction,
    button: Button,
    style: &StyleRefinement,
    label: Vec<AnyElement>,
    cx: &mut App,
) -> AnyElement {
    let Some(scope) = current_scope(cx) else {
        return hidden();
    };
    let position = scope.state.read(cx).flow().position();
    let shown = position.is_some_and(|at| visible(action, at.first, at.last, at.required));
    if !shown {
        return hidden();
    }
    let mut button = button.on_click(move |_, window, cx| perform(action, &scope, window, cx));
    button.style().refine(style);
    let button = button.children(label);
    if action == NavAction::Previous {
        at_start(button).into_any_element()
    } else {
        button.into_any_element()
    }
}

/// Keeps the Previous button at the start of the actions row: a box that takes the free
/// space of the row, with the button at its start. (An auto margin on the button would do the
/// same in CSS, but GPUI loses the gaps of the row with an auto margin.)
fn at_start(button: Button) -> Div {
    div().flex().flex_1().child(button)
}

/// A click on a choice focuses the root and checks or toggles the choice.
fn choose_on_click(
    scope: &Scope,
    item: SharedString,
    value: SharedString,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let state = scope.state.clone();
    move |_, window, cx| {
        window.focus(state.read(cx).focus_handle());
        state.update(cx, |state, cx| state.choose(&item, &value, cx));
    }
}

/// The progress text box: small medium muted text, at least 14 digits wide and one line high,
/// as wide as its content.
fn progress_box(theme: &Theme) -> Div {
    let mut progress = div()
        .min_h(px(16.))
        .min_w(px(113.))
        .text_size(theme.text_xs)
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.muted_foreground);
    progress.style().align_self = Some(AlignSelf::FlexStart);
    progress
}

/// The title and the description of an item, with no space between them.
fn header(
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    theme: &Theme,
) -> Option<Div> {
    if title.is_none() && description.is_none() {
        return None;
    }
    Some(
        div()
            .flex()
            .flex_col()
            .children(title.map(|title| {
                div()
                    .text_size(theme.text_base)
                    .line_height(px(22.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(title)
            }))
            .children(description.map(|description| {
                div()
                    .text_size(theme.text_sm)
                    .line_height(px(20.))
                    .text_color(theme.muted_foreground)
                    .child(description)
            })),
    )
}

/// The default error of an item.
fn error_message(required: bool) -> &'static str {
    if required {
        "Choose an answer to continue."
    } else {
        "Choose an answer or skip this question."
    }
}

/// The colors of a choice row.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ChoiceColors {
    background: Hsla,
    border: Hsla,
    hover_background: Option<Hsla>,
}

/// The row colors: muted when checked, the destructive border when invalid (which wins), and
/// a hover background only when unchecked.
fn choice_colors(checked: bool, invalid: bool, theme: &Theme) -> ChoiceColors {
    let dark = theme.mode() == ThemeMode::Dark;
    let background = match (checked, dark) {
        (true, _) => theme.muted,
        (false, true) => theme.input.opacity(0.2),
        (false, false) => transparent_black(),
    };
    let border = match (invalid, checked) {
        (true, _) => theme.destructive,
        (false, true) => theme.primary.opacity(0.4),
        (false, false) => theme.input,
    };
    ChoiceColors {
        background,
        border,
        hover_background: (!checked).then(|| theme.muted.opacity(0.5)),
    }
}

/// A choice row: the indicator, the label and the shortcut, at least 44px high.
fn choice_row(value: &SharedString, colors: &ChoiceColors, theme: &Theme) -> Stateful<Div> {
    div()
        .id(ElementId::Name(value.clone()))
        .relative()
        .flex()
        .items_start()
        .min_h(px(44.))
        .gap_2p5()
        .rounded(theme.radius_lg)
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .px_3()
        .py_2p5()
        .text_size(theme.text_sm)
        .cursor_pointer()
        .when_some(colors.hover_background, |row, hover| {
            row.hover(move |style| style.bg(hover))
        })
}

/// The colors of a choice indicator.
#[derive(Clone, Copy, Debug, PartialEq)]
struct IndicatorColors {
    background: Hsla,
    border: Hsla,
    foreground: Hsla,
}

/// Primary when checked; else the input border, on a translucent input background in dark
/// mode.
fn indicator_colors(checked: bool, theme: &Theme) -> IndicatorColors {
    if checked {
        return IndicatorColors {
            background: theme.primary,
            border: theme.primary,
            foreground: theme.primary_foreground,
        };
    }
    let background = if theme.mode() == ThemeMode::Dark {
        theme.input.opacity(0.3)
    } else {
        transparent_black()
    };
    IndicatorColors {
        background,
        border: theme.input,
        foreground: theme.foreground,
    }
}

/// How far the indicator and the shortcut sit below the top of the label.
fn label_offset(has_description: bool) -> gpui::Pixels {
    if has_description { px(2.) } else { px(1.8) }
}

/// The 16px radio (circle with a dot) or checkbox (square with a check) of a choice.
fn indicator(multiple: bool, checked: bool, has_description: bool, theme: &Theme) -> Div {
    let colors = indicator_colors(checked, theme);
    let mark = if multiple {
        Icon::new(IconName::Check).size(px(14.)).into_any_element()
    } else {
        div()
            .size_2()
            .rounded_full()
            .bg(theme.primary_foreground)
            .into_any_element()
    };
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(px(16.))
        .mt(label_offset(has_description))
        .border_1()
        .border_color(colors.border)
        .bg(colors.background)
        .text_color(colors.foreground)
        .map(|box_| {
            if multiple {
                box_.rounded(px(4.))
            } else {
                box_.rounded_full()
            }
        })
        .when(checked, |box_| box_.child(mark))
}

/// The label column of a choice: its children, then its muted description 2px below.
fn choice_label(children: Vec<AnyElement>, description: Option<AnyElement>, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap_0p5()
        .line_height(relative(1.375))
        .children(children)
        .children(
            description
                .map(|description| div().text_color(theme.muted_foreground).child(description)),
        )
}

/// The key of a choice in a 20px box at the end of its row.
fn shortcut_badge(label: SharedString, has_description: bool, theme: &Theme) -> Div {
    div()
        .ml_auto()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(px(20.))
        .mt(label_offset(has_description))
        .rounded(theme.radius_md)
        .border_1()
        .border_color(theme.input)
        .bg(theme.background)
        .text_color(theme.muted_foreground)
        .font_family(theme.font_mono.clone())
        .text_size(px(10.))
        .font_weight(FontWeight::MEDIUM)
        .line_height(relative(1.))
        .child(label)
}

/// The key shown on the choice at `index`: A to Z, or 1 to 9.
fn shortcut_label(shortcuts: QuestionnaireShortcuts, index: usize) -> Option<SharedString> {
    let (first, count) = match shortcuts {
        QuestionnaireShortcuts::None => return None,
        QuestionnaireShortcuts::Letters => (b'A', 26),
        QuestionnaireShortcuts::Numbers => (b'1', 9),
    };
    let offset = u8::try_from(index).ok().filter(|offset| *offset < count)?;
    Some(char::from(first + offset).to_string().into())
}

/// The index of the choice a key selects: letters in either case, or the digits 1 to 9.
fn shortcut_index(shortcuts: QuestionnaireShortcuts, key: &str) -> Option<usize> {
    let mut chars = key.chars();
    let (Some(key), None) = (chars.next(), chars.next()) else {
        return None;
    };
    match shortcuts {
        QuestionnaireShortcuts::None => None,
        QuestionnaireShortcuts::Letters if key.is_ascii_alphabetic() => {
            Some(usize::from(key.to_ascii_lowercase() as u8 - b'a'))
        }
        QuestionnaireShortcuts::Numbers if ('1'..='9').contains(&key) => {
            Some(usize::from(key as u8 - b'1'))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setters_store_values() {
        let root = Questionnaire::new()
            .id("plan")
            .items([QuestionnaireItemDefinition::new("task")])
            .default_item("task")
            .shortcuts(QuestionnaireShortcuts::Letters)
            .on_submit(|_, _, _| {})
            .w_full()
            .child("progress");
        assert_eq!(root.id, ElementId::Name("plan".into()));
        assert_eq!(root.items, vec![QuestionnaireItemDefinition::new("task")]);
        assert_eq!(root.default_item, Some("task".into()));
        assert_eq!(root.shortcuts, QuestionnaireShortcuts::Letters);
        assert!(root.on_submit.is_some());
        assert!(root.style.size.width.is_some());
        assert_eq!(root.children.len(), 1);

        let progress = QuestionnaireProgress::new().content(|_, _| div().into_any_element());
        assert!(progress.content.is_some());

        let item = QuestionnaireItem::new()
            .name("task")
            .title("Title")
            .description("Description")
            .invalid(true)
            .animated(true)
            .child("choices");
        assert_eq!(item.name, SharedString::from("task"));
        assert!(item.title.is_some());
        assert!(item.description.is_some());
        assert!(item.invalid);
        assert!(item.animated);
        assert_eq!(item.children.len(), 1);

        assert_eq!(QuestionnaireChoices::new().child("a").children.len(), 1);
        let choice = QuestionnaireChoice::new()
            .value("feature")
            .description("Details")
            .child("New feature");
        assert_eq!(choice.value, SharedString::from("feature"));
        assert!(choice.description.is_some());
        assert_eq!(choice.children.len(), 1);

        let input = QuestionnaireInput::new().placeholder("Describe…");
        assert_eq!(input.placeholder, SharedString::from("Describe…"));
        assert_eq!(QuestionnaireError::new().child("Bad").children.len(), 1);
        assert_eq!(QuestionnaireActions::new().child("a").children.len(), 1);

        let next = QuestionnaireNext::new()
            .id("next")
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Small)
            .disabled(true)
            .child("Go");
        assert_eq!(next.id, ElementId::Name("next".into()));
        assert_eq!(next.variant, ButtonVariant::Secondary);
        assert_eq!(next.size, ButtonSize::Small);
        assert!(next.disabled);
        assert_eq!(next.children.len(), 1);
    }

    #[test]
    fn defaults() {
        let root = Questionnaire::new();
        assert!(root.state.is_none());
        assert!(root.items.is_empty());
        assert_eq!(root.default_item, None);
        assert_eq!(root.shortcuts, QuestionnaireShortcuts::None);
        assert!(root.on_submit.is_none());
        assert!(QuestionnaireProgress::new().content.is_none());
        let item = QuestionnaireItem::new();
        assert!(item.name.is_empty());
        assert!(item.title.is_none());
        assert!(item.description.is_none());
        assert!(!item.invalid);
        assert!(!item.animated);
        let choice = QuestionnaireChoice::new();
        assert!(choice.value.is_empty());
        assert!(choice.description.is_none());
        assert!(QuestionnaireInput::new().placeholder.is_empty());
        assert!(QuestionnaireError::new().children.is_empty());
    }

    #[test]
    fn id_defaults_to_call_site() {
        assert_ne!(Questionnaire::new().id, Questionnaire::new().id);
        assert_ne!(QuestionnaireInput::new().id, QuestionnaireInput::new().id);
        assert_ne!(QuestionnaireNext::new().id, QuestionnaireNext::new().id);
        assert_ne!(QuestionnairePrevious::new().id, QuestionnaireSkip::new().id);
    }

    #[test]
    fn action_defaults() {
        let previous = QuestionnairePrevious::new();
        let skip = QuestionnaireSkip::new();
        let next = QuestionnaireNext::new();
        let submit = QuestionnaireSubmit::new();
        assert_eq!(
            [previous.variant, skip.variant, next.variant, submit.variant],
            [
                ButtonVariant::Outline,
                ButtonVariant::Outline,
                ButtonVariant::Primary,
                ButtonVariant::Primary
            ]
        );
        for (size, disabled, children) in [
            (previous.size, previous.disabled, previous.children.len()),
            (skip.size, skip.disabled, skip.children.len()),
            (next.size, next.disabled, next.children.len()),
            (submit.size, submit.disabled, submit.children.len()),
        ] {
            assert_eq!((size, disabled, children), (ButtonSize::Medium, false, 0));
        }
    }

    #[test]
    fn choice_colors_follow_checked_invalid_and_mode() {
        let (light, dark) = (Theme::light(), Theme::dark());
        let none = transparent_black();
        let cases = [
            (
                false,
                false,
                &light,
                none,
                light.input,
                Some(light.muted.opacity(0.5)),
            ),
            (
                false,
                false,
                &dark,
                dark.input.opacity(0.2),
                dark.input,
                Some(dark.muted.opacity(0.5)),
            ),
            (
                true,
                false,
                &light,
                light.muted,
                light.primary.opacity(0.4),
                None,
            ),
            (
                true,
                false,
                &dark,
                dark.muted,
                dark.primary.opacity(0.4),
                None,
            ),
            (
                false,
                true,
                &light,
                none,
                light.destructive,
                Some(light.muted.opacity(0.5)),
            ),
            (
                false,
                true,
                &dark,
                dark.input.opacity(0.2),
                dark.destructive,
                Some(dark.muted.opacity(0.5)),
            ),
            (true, true, &light, light.muted, light.destructive, None),
            (true, true, &dark, dark.muted, dark.destructive, None),
        ];
        for (checked, invalid, theme, background, border, hover_background) in cases {
            assert_eq!(
                choice_colors(checked, invalid, theme),
                ChoiceColors {
                    background,
                    border,
                    hover_background
                },
                "checked {checked}, invalid {invalid}, {:?}",
                theme.mode()
            );
        }
    }

    #[test]
    fn indicator_colors_follow_checked_and_mode() {
        let (light, dark) = (Theme::light(), Theme::dark());
        for theme in [&light, &dark] {
            assert_eq!(
                indicator_colors(true, theme),
                IndicatorColors {
                    background: theme.primary,
                    border: theme.primary,
                    foreground: theme.primary_foreground
                }
            );
        }
        assert_eq!(
            indicator_colors(false, &light).background,
            transparent_black()
        );
        assert_eq!(indicator_colors(false, &light).border, light.input);
        assert_eq!(
            indicator_colors(false, &dark).background,
            dark.input.opacity(0.3)
        );
        assert_eq!(indicator_colors(false, &dark).border, dark.input);
    }

    #[test]
    fn shortcut_keys_follow_the_mode() {
        use QuestionnaireShortcuts::*;
        assert_eq!(shortcut_label(None, 0), Option::None);
        assert_eq!(shortcut_label(Letters, 0), Some("A".into()));
        assert_eq!(shortcut_label(Letters, 25), Some("Z".into()));
        assert_eq!(shortcut_label(Letters, 26), Option::None);
        assert_eq!(shortcut_label(Numbers, 0), Some("1".into()));
        assert_eq!(shortcut_label(Numbers, 8), Some("9".into()));
        assert_eq!(shortcut_label(Numbers, 9), Option::None);
        assert_eq!(shortcut_index(Letters, "a"), Some(0));
        assert_eq!(shortcut_index(Letters, "C"), Some(2));
        assert_eq!(shortcut_index(Letters, "1"), Option::None);
        assert_eq!(shortcut_index(Letters, "enter"), Option::None);
        assert_eq!(shortcut_index(Numbers, "1"), Some(0));
        assert_eq!(shortcut_index(Numbers, "9"), Some(8));
        assert_eq!(shortcut_index(Numbers, "0"), Option::None);
        assert_eq!(shortcut_index(Numbers, "a"), Option::None);
        assert_eq!(shortcut_index(None, "a"), Option::None);
    }

    #[test]
    fn error_message_follows_required() {
        assert_eq!(error_message(true), "Choose an answer to continue.");
        assert_eq!(
            error_message(false),
            "Choose an answer or skip this question."
        );
    }
}
