//! The state of a [`Questionnaire`](super::Questionnaire): the item definitions, the active
//! item, the answers, the skip and validation flags and the freeform inputs, with the rules
//! of navigation, validation, skip, reset and answers.

use std::collections::HashMap;

use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, SharedString,
    Subscription, Window,
};

use crate::components::input::{InputEvent, InputState};

/// Whether an item has an answer (shadcn `QuestionnaireItemStatus`).
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionnaireItemStatus {
    #[default]
    Unanswered,
    Answered,
    Skipped,
}

/// Emitted by [`QuestionnaireState`] when the user changes the answer of an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuestionnaireEvent {
    Change { item: SharedString },
}

/// One step of a questionnaire: its name, whether it must be answered, whether it takes
/// several answers, whether it applies, and its default answers.
#[derive(Clone, Debug, PartialEq)]
pub struct QuestionnaireItemDefinition {
    name: SharedString,
    required: bool,
    multiple: bool,
    disabled: bool,
    default_answers: Vec<SharedString>,
    default_text: SharedString,
}

impl QuestionnaireItemDefinition {
    /// An optional, enabled item with a single answer and no default answer.
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            required: false,
            multiple: false,
            disabled: false,
            default_answers: Vec::new(),
            default_text: SharedString::default(),
        }
    }

    /// Requires an answer before Next or Submit, and hides Skip.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Lets the item take several fixed answers: its choices are checkboxes.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Leaves the item out of the progress, the navigation, the validation and the answers.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The values of the choices checked at first and after a reset. A single-answer item
    /// keeps only the first one.
    pub fn default_answers(
        mut self,
        values: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_answers = values.into_iter().map(Into::into).collect();
        self
    }

    /// The text of the freeform input at first and after a reset.
    pub fn default_text(mut self, text: impl Into<SharedString>) -> Self {
        self.default_text = text.into();
        self
    }
}

/// The answers of the enabled items, as a submit reports them (shadcn `FormData`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuestionnaireAnswers {
    items: HashMap<SharedString, (QuestionnaireItemStatus, Vec<SharedString>)>,
}

impl QuestionnaireAnswers {
    /// The first answer of the item, or None when it has none.
    pub fn get(&self, item: &str) -> Option<SharedString> {
        self.get_all(item).into_iter().next()
    }

    /// Every answer of the item: the checked choices in the order they were checked, then
    /// the text. Empty for an unknown, disabled or skipped item.
    pub fn get_all(&self, item: &str) -> Vec<SharedString> {
        self.items
            .get(item)
            .map(|(_, values)| values.clone())
            .unwrap_or_default()
    }

    /// The status of the item; `Unanswered` for an unknown or disabled item.
    pub fn status(&self, item: &str) -> QuestionnaireItemStatus {
        self.items
            .get(item)
            .map(|(status, _)| *status)
            .unwrap_or_default()
    }
}

/// The active item, the answers, the skip and validation flags and the freeform inputs of a
/// [`Questionnaire`](super::Questionnaire). Create it in a view with
/// `cx.new(QuestionnaireState::new)` to read or set the active item and the answers, and subscribe
/// to [`QuestionnaireEvent`].
pub struct QuestionnaireState {
    focus_handle: FocusHandle,
    flow: Flow,
    inputs: HashMap<SharedString, Entity<InputState>>,
    subscriptions: Vec<Subscription>,
}

impl EventEmitter<QuestionnaireEvent> for QuestionnaireState {}

impl QuestionnaireState {
    /// A state without items, answers or active item.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            flow: Flow::default(),
            inputs: HashMap::new(),
            subscriptions: Vec::new(),
        }
    }

    /// The name of the active item.
    pub fn item(&self) -> Option<SharedString> {
        self.flow.active.clone()
    }

    /// Makes the item active, without validation.
    pub fn set_item(&mut self, item: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.flow.active = Some(item.into());
        cx.notify();
    }

    /// Whether the item is answered, skipped or unanswered.
    pub fn status(&self, item: &str) -> QuestionnaireItemStatus {
        self.flow.status(item)
    }

    /// The answers of the enabled items now.
    pub fn answers(&self) -> QuestionnaireAnswers {
        self.flow.answers()
    }

    /// Restores the default answers and texts, clears the skip and validation flags and makes
    /// the default item active.
    pub fn reset(&mut self, cx: &mut Context<Self>) {
        self.flow.reset();
        for (item, input) in &self.inputs {
            let text = self.flow.text(item);
            input.update(cx, |input, cx| input.set_text(text, cx));
        }
        cx.notify();
    }

    pub(crate) fn focus_handle(&self) -> &FocusHandle {
        &self.focus_handle
    }

    pub(crate) fn flow(&self) -> &Flow {
        &self.flow
    }

    /// Runs a step of the flow without notifying: for the values a part records as it renders.
    pub(crate) fn record<R>(&mut self, step: impl FnOnce(&mut Flow) -> R) -> R {
        step(&mut self.flow)
    }

    /// Runs a step of the flow and notifies.
    pub(crate) fn navigate<R>(
        &mut self,
        cx: &mut Context<Self>,
        step: impl FnOnce(&mut Flow) -> R,
    ) -> R {
        let result = step(&mut self.flow);
        cx.notify();
        result
    }

    /// Checks or toggles a choice of the item, as a click does, and emits
    /// [`QuestionnaireEvent::Change`] when the answers changed.
    pub(crate) fn choose(
        &mut self,
        item: &SharedString,
        value: &SharedString,
        cx: &mut Context<Self>,
    ) -> bool {
        let changed = self.flow.select(item, value);
        if changed {
            cx.emit(QuestionnaireEvent::Change { item: item.clone() });
            cx.notify();
        }
        changed
    }

    /// Chooses the choice at `index` of the active item.
    pub(crate) fn choose_index(&mut self, index: usize, cx: &mut Context<Self>) -> bool {
        let Some((item, value)) = self.flow.active_choice(index) else {
            return false;
        };
        self.choose(&item, &value, cx)
    }

    /// Checks the next or the previous choice of the active single-answer item.
    pub(crate) fn step(&mut self, forward: bool, cx: &mut Context<Self>) -> bool {
        let Some((item, value)) = self.flow.stepped_choice(forward) else {
            return false;
        };
        self.choose(&item, &value, cx)
    }

    /// The text field of the item, created on first use with its text.
    pub(crate) fn input(
        &mut self,
        item: &SharedString,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if let Some(input) = self.inputs.get(item) {
            return input.clone();
        }
        let text = self.flow.text(item);
        let input = cx.new(|cx| {
            let mut input = InputState::new(cx);
            input.set_text(text, cx);
            input
        });
        let name = item.clone();
        self.subscriptions.push(
            cx.subscribe(&input, move |this, input, _: &InputEvent, cx| {
                let text = input.read(cx).text();
                this.flow.set_text(&name, text);
                cx.emit(QuestionnaireEvent::Change { item: name.clone() });
                cx.notify();
            }),
        );
        self.inputs.insert(item.clone(), input.clone());
        input
    }

    /// Whether one of the freeform inputs has the focus.
    pub(crate) fn is_typing(&self, window: &Window, cx: &App) -> bool {
        self.inputs
            .values()
            .any(|input| input.read(cx).focus_handle(cx).is_focused(window))
    }
}

/// One of the navigation actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NavAction {
    Previous,
    Skip,
    Next,
    Submit,
}

/// Whether an action shows for the active item: Previous after the first item, Skip on an
/// optional item, Next before the last item, Submit on the last one.
pub(crate) fn visible(action: NavAction, first: bool, last: bool, required: bool) -> bool {
    match action {
        NavAction::Previous => !first,
        NavAction::Skip => !required,
        NavAction::Next => !last,
        NavAction::Submit => last,
    }
}

/// What a confirm key did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Confirmation {
    Ignored,
    Moved,
    Submit,
}

/// Where the active item is: first, last, and whether it is required.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Position {
    pub(crate) first: bool,
    pub(crate) last: bool,
    pub(crate) required: bool,
}

/// The answers and flags of one item.
#[derive(Clone, Debug, Default, PartialEq)]
struct Entry {
    checked: Vec<SharedString>,
    text: SharedString,
    text_selected: bool,
    skipped: bool,
    attempted: bool,
    external_invalid: bool,
    choices: Vec<SharedString>,
}

impl Entry {
    /// Restores the default answers of the definition and clears the flags.
    fn seed(&mut self, definition: &QuestionnaireItemDefinition) {
        let defaults = &definition.default_answers;
        self.checked = if definition.multiple {
            defaults.clone()
        } else {
            defaults.iter().take(1).cloned().collect()
        };
        self.text = definition.default_text.clone();
        self.text_selected =
            !self.text.trim().is_empty() && (definition.multiple || defaults.is_empty());
        self.skipped = false;
        self.attempted = false;
    }

    fn status(&self) -> QuestionnaireItemStatus {
        if self.skipped {
            QuestionnaireItemStatus::Skipped
        } else if !self.checked.is_empty() || self.text_selected {
            QuestionnaireItemStatus::Answered
        } else {
            QuestionnaireItemStatus::Unanswered
        }
    }

    /// The checked values, then the selected text.
    fn values(&self) -> Vec<SharedString> {
        let text = self.text_selected.then(|| self.text.clone());
        self.checked.iter().cloned().chain(text).collect()
    }
}

/// The rules of a questionnaire, without GPUI: definitions, active item and answers.
#[derive(Debug, Default)]
pub(crate) struct Flow {
    items: Vec<QuestionnaireItemDefinition>,
    default_item: Option<SharedString>,
    active: Option<SharedString>,
    started: bool,
    entries: HashMap<SharedString, Entry>,
}

impl Flow {
    /// Takes the definitions of a render: seeds the items seen for the first time, then makes
    /// sure an enabled item is active.
    pub(crate) fn sync(
        &mut self,
        items: Vec<QuestionnaireItemDefinition>,
        default_item: Option<SharedString>,
    ) {
        for definition in &items {
            self.entries
                .entry(definition.name.clone())
                .or_insert_with(|| {
                    let mut entry = Entry::default();
                    entry.seed(definition);
                    entry
                });
        }
        self.items = items;
        self.default_item = default_item;
        self.fix_active();
    }

    /// Keeps an enabled active item. Else, on the first render, the default item when it is
    /// enabled; after that, or without one, the first enabled item.
    fn fix_active(&mut self) {
        let active = self.active.as_ref().filter(|item| self.is_enabled(item));
        if active.is_none() {
            let preferred = self
                .default_item
                .clone()
                .filter(|item| !self.started && self.is_enabled(item));
            self.active = preferred.or_else(|| self.enabled_names().into_iter().next());
        }
        self.started = true;
    }

    pub(crate) fn active(&self) -> Option<&SharedString> {
        self.active.as_ref()
    }

    /// Whether the item is the active item and enabled.
    pub(crate) fn is_active(&self, item: &str) -> bool {
        self.active.as_ref().is_some_and(|active| active == item) && self.is_enabled(item)
    }

    fn definition(&self, item: &str) -> Option<&QuestionnaireItemDefinition> {
        self.items.iter().find(|definition| definition.name == item)
    }

    fn is_enabled(&self, item: &str) -> bool {
        self.definition(item)
            .is_some_and(|definition| !definition.disabled)
    }

    pub(crate) fn is_required(&self, item: &str) -> bool {
        self.definition(item)
            .is_some_and(|definition| definition.required)
    }

    pub(crate) fn is_multiple(&self, item: &str) -> bool {
        self.definition(item)
            .is_some_and(|definition| definition.multiple)
    }

    fn enabled_names(&self) -> Vec<SharedString> {
        self.items
            .iter()
            .filter(|definition| !definition.disabled)
            .map(|definition| definition.name.clone())
            .collect()
    }

    /// The 1-based position of the active item among the enabled items, and their number.
    pub(crate) fn progress(&self) -> (usize, usize) {
        progress(
            &self.items,
            self.active.as_ref().map(|active| active.as_ref()),
        )
    }

    /// Where the active item is, or None without an active item.
    pub(crate) fn position(&self) -> Option<Position> {
        let active = self.active.as_ref().filter(|item| self.is_enabled(item))?;
        let names = self.enabled_names();
        Some(Position {
            first: names.first() == Some(active),
            last: names.last() == Some(active),
            required: self.is_required(active),
        })
    }

    /// The enabled item after (or before) the active one.
    fn neighbour(&self, forward: bool) -> Option<SharedString> {
        let names = self.enabled_names();
        let index = names
            .iter()
            .position(|name| Some(name) == self.active.as_ref())?;
        let target = if forward {
            index.checked_add(1)?
        } else {
            index.checked_sub(1)?
        };
        names.get(target).cloned()
    }

    fn entry_mut(&mut self, item: &SharedString) -> &mut Entry {
        self.entries.entry(item.clone()).or_default()
    }

    pub(crate) fn status(&self, item: &str) -> QuestionnaireItemStatus {
        self.entries
            .get(item)
            .map(Entry::status)
            .unwrap_or_default()
    }

    pub(crate) fn text(&self, item: &str) -> SharedString {
        self.entries
            .get(item)
            .map(|entry| entry.text.clone())
            .unwrap_or_default()
    }

    pub(crate) fn is_checked(&self, item: &str, value: &str) -> bool {
        self.entries
            .get(item)
            .is_some_and(|entry| entry.checked.iter().any(|checked| checked == value))
    }

    fn is_skipped_optional(&self, item: &str) -> bool {
        self.status(item) == QuestionnaireItemStatus::Skipped && !self.is_required(item)
    }

    fn is_externally_invalid(&self, item: &str) -> bool {
        self.entries
            .get(item)
            .is_some_and(|entry| entry.external_invalid)
    }

    /// Disabled, skipped and optional, or answered and not marked invalid by the host.
    fn is_valid(&self, item: &str) -> bool {
        !self.is_enabled(item)
            || self.is_skipped_optional(item)
            || (!self.is_externally_invalid(item)
                && self.status(item) == QuestionnaireItemStatus::Answered)
    }

    /// Whether the item shows its error: marked invalid by the host, or not valid after a
    /// validation attempt. Never when disabled or skipped and optional.
    pub(crate) fn is_invalid(&self, item: &str) -> bool {
        let attempted = self.entries.get(item).is_some_and(|entry| entry.attempted);
        self.is_enabled(item)
            && !self.is_skipped_optional(item)
            && (self.is_externally_invalid(item) || (attempted && !self.is_valid(item)))
    }

    /// Checks the choice (single answer: only it, and deselects the text) or toggles it
    /// (multiple answers). Clears the skip. Returns whether the answers changed.
    pub(crate) fn select(&mut self, item: &SharedString, value: &SharedString) -> bool {
        let multiple = self.is_multiple(item);
        let entry = self.entry_mut(item);
        let before = entry.clone();
        if multiple {
            if let Some(index) = entry.checked.iter().position(|checked| checked == value) {
                entry.checked.remove(index);
            } else {
                entry.checked.push(value.clone());
            }
        } else {
            entry.checked = vec![value.clone()];
            entry.text_selected = false;
        }
        entry.skipped = false;
        *entry != before
    }

    /// Takes the text of the freeform input: a text that is not blank becomes an answer, and
    /// in a single-answer item replaces the choices. Clears the skip.
    pub(crate) fn set_text(&mut self, item: &SharedString, text: SharedString) {
        let multiple = self.is_multiple(item);
        let entry = self.entry_mut(item);
        entry.text_selected = !text.trim().is_empty();
        entry.text = text;
        if entry.text_selected && !multiple {
            entry.checked.clear();
        }
        entry.skipped = false;
    }

    /// Validates the active item and, when it is valid, moves to the next enabled item.
    pub(crate) fn next(&mut self) {
        let Some(active) = self.active.clone() else {
            return;
        };
        self.entry_mut(&active).attempted = true;
        if self.is_valid(&active)
            && let Some(next) = self.neighbour(true)
        {
            self.active = Some(next);
        }
    }

    /// Moves to the previous enabled item, without validation.
    pub(crate) fn previous(&mut self) {
        if let Some(previous) = self.neighbour(false) {
            self.active = Some(previous);
        }
    }

    /// Validates every enabled item. Opens the first invalid one, or returns the answers.
    pub(crate) fn submit(&mut self) -> Option<QuestionnaireAnswers> {
        let names = self.enabled_names();
        for name in &names {
            self.entry_mut(name).attempted = true;
        }
        if let Some(invalid) = names.iter().find(|name| !self.is_valid(name)) {
            self.active = Some(invalid.clone());
            return None;
        }
        Some(self.answers())
    }

    /// Skips the active optional item: clears its answers and moves on. Returns true when it
    /// was the last item, which the caller then submits.
    pub(crate) fn skip(&mut self) -> bool {
        let Some(active) = self.active.clone() else {
            return false;
        };
        if self.is_required(&active) {
            return false;
        }
        let entry = self.entry_mut(&active);
        entry.checked.clear();
        entry.text_selected = false;
        entry.skipped = true;
        match self.neighbour(true) {
            Some(next) => {
                self.active = Some(next);
                false
            }
            None => true,
        }
    }

    /// Enter (or, with `force`, Cmd or Ctrl + Enter): on an answered item, or always when forced,
    /// submits on the last item and does Next on the others.
    pub(crate) fn confirm(&mut self, force: bool) -> Confirmation {
        let Some(position) = self.position() else {
            return Confirmation::Ignored;
        };
        let answered = self
            .active
            .as_ref()
            .is_some_and(|item| self.status(item) == QuestionnaireItemStatus::Answered);
        if !force && !answered {
            return Confirmation::Ignored;
        }
        if position.last {
            return Confirmation::Submit;
        }
        self.next();
        Confirmation::Moved
    }

    /// The answers of every enabled item; a skipped item has none.
    pub(crate) fn answers(&self) -> QuestionnaireAnswers {
        let items = self
            .enabled_names()
            .into_iter()
            .map(|name| {
                let status = self.status(&name);
                let values = match (status, self.entries.get(&name)) {
                    (QuestionnaireItemStatus::Skipped, _) | (_, None) => Vec::new(),
                    (_, Some(entry)) => entry.values(),
                };
                (name, (status, values))
            })
            .collect();
        QuestionnaireAnswers { items }
    }

    /// Restores every default and makes the default item, or the first enabled one, active.
    pub(crate) fn reset(&mut self) {
        for definition in self.items.clone() {
            self.entry_mut(&definition.name).seed(&definition);
        }
        self.active = None;
        self.started = false;
        self.fix_active();
    }

    /// Records, as the item renders, whether the host marks it invalid, and forgets its
    /// choices, which its choices then add again.
    pub(crate) fn begin_item(&mut self, item: &SharedString, invalid: bool) {
        let entry = self.entry_mut(item);
        entry.external_invalid = invalid;
        entry.choices.clear();
    }

    /// Records a choice of the item as it renders and returns its index.
    pub(crate) fn register_choice(&mut self, item: &SharedString, value: &SharedString) -> usize {
        let choices = &mut self.entry_mut(item).choices;
        choices.push(value.clone());
        choices.len() - 1
    }

    /// The active item and the value of its choice at `index`.
    fn active_choice(&self, index: usize) -> Option<(SharedString, SharedString)> {
        let item = self.active.clone()?;
        let value = self.entries.get(&item)?.choices.get(index)?.clone();
        Some((item, value))
    }

    /// The active single-answer item and the choice after (or before) its checked one.
    fn stepped_choice(&self, forward: bool) -> Option<(SharedString, SharedString)> {
        let item = self.active.clone().filter(|item| !self.is_multiple(item))?;
        let entry = self.entries.get(&item)?;
        let value = stepped(&entry.choices, entry.checked.first(), forward)?;
        Some((item, value))
    }
}

/// The 1-based position of `active` among the enabled items (0 when it is not one of
/// them), and the number of enabled items.
pub(crate) fn progress(
    items: &[QuestionnaireItemDefinition],
    active: Option<&str>,
) -> (usize, usize) {
    let enabled: Vec<&QuestionnaireItemDefinition> = items
        .iter()
        .filter(|definition| !definition.disabled)
        .collect();
    let current = enabled
        .iter()
        .position(|definition| Some(definition.name.as_ref()) == active)
        .map_or(0, |index| index + 1);
    (current, enabled.len())
}

/// The value after (or before) `current`, wrapping around; the first (or the last) one without
/// a current value.
pub(crate) fn stepped(
    values: &[SharedString],
    current: Option<&SharedString>,
    forward: bool,
) -> Option<SharedString> {
    let count = values.len();
    if count == 0 {
        return None;
    }
    let index = current.and_then(|current| values.iter().position(|value| value == current));
    let target = match (index, forward) {
        (None, true) => 0,
        (None, false) => count - 1,
        (Some(index), true) => (index + 1) % count,
        (Some(index), false) => (index + count - 1) % count,
    };
    Some(values[target].clone())
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    fn def(name: &'static str) -> QuestionnaireItemDefinition {
        QuestionnaireItemDefinition::new(name)
    }

    fn s(value: &str) -> SharedString {
        SharedString::from(value.to_owned())
    }

    fn flow(items: Vec<QuestionnaireItemDefinition>, default_item: Option<&str>) -> Flow {
        let mut flow = Flow::default();
        flow.sync(items, default_item.map(s));
        flow
    }

    fn three_required() -> Vec<QuestionnaireItemDefinition> {
        vec![
            def("a").required(true),
            def("b").required(true),
            def("c").required(true),
        ]
    }

    #[test]
    fn definition_setters_store_values() {
        let definition = def("verification")
            .required(true)
            .multiple(true)
            .disabled(true)
            .default_answers(["tests", "typecheck"])
            .default_text("Keep it");
        assert_eq!(definition.name, s("verification"));
        assert!(definition.required);
        assert!(definition.multiple);
        assert!(definition.disabled);
        assert_eq!(definition.default_answers, vec![s("tests"), s("typecheck")]);
        assert_eq!(definition.default_text, s("Keep it"));
    }

    #[test]
    fn definition_defaults() {
        let definition = def("task");
        assert!(!definition.required);
        assert!(!definition.multiple);
        assert!(!definition.disabled);
        assert!(definition.default_answers.is_empty());
        assert!(definition.default_text.is_empty());
    }

    #[test]
    fn initial_item_is_the_default_or_the_first_enabled_item() {
        assert_eq!(flow(three_required(), None).active(), Some(&s("a")));
        assert_eq!(flow(three_required(), Some("b")).active(), Some(&s("b")));
        assert_eq!(flow(three_required(), Some("zzz")).active(), Some(&s("a")));
        let disabled_default = vec![def("a"), def("b").disabled(true)];
        assert_eq!(flow(disabled_default, Some("b")).active(), Some(&s("a")));
        let first_disabled = vec![def("a").disabled(true), def("b")];
        assert_eq!(flow(first_disabled, None).active(), Some(&s("b")));
        assert_eq!(flow(vec![def("a").disabled(true)], None).active(), None);

        let mut set_before = Flow {
            active: Some(s("c")),
            ..Flow::default()
        };
        set_before.sync(three_required(), Some(s("b")));
        assert_eq!(set_before.active(), Some(&s("c")));

        let mut later = flow(three_required(), Some("b"));
        later.sync(
            vec![def("a"), def("b").disabled(true), def("c")],
            Some(s("b")),
        );
        assert_eq!(later.active(), Some(&s("a")));
    }

    #[test]
    fn progress_counts_enabled_items() {
        let items = vec![def("a"), def("b").disabled(true), def("c")];
        assert_eq!(progress(&items, Some("a")), (1, 2));
        assert_eq!(progress(&items, Some("c")), (2, 2));
        assert_eq!(progress(&items, Some("b")), (0, 2));
        assert_eq!(progress(&items, None), (0, 2));
        assert_eq!(progress(&[], None), (0, 0));
    }

    #[test]
    fn selecting_replaces_the_single_answer() {
        let mut flow = flow(vec![def("a")], None);
        flow.set_text(&s("a"), s("other"));
        assert!(flow.select(&s("a"), &s("x")));
        assert!(flow.select(&s("a"), &s("y")));
        assert_eq!(flow.answers().get_all("a"), vec![s("y")]);
        assert_eq!(flow.text("a"), s("other"));
        assert!(!flow.select(&s("a"), &s("y")));
    }

    #[test]
    fn toggling_keeps_the_other_answers() {
        let mut flow = flow(vec![def("a").multiple(true)], None);
        flow.select(&s("a"), &s("y"));
        flow.select(&s("a"), &s("x"));
        flow.select(&s("a"), &s("z"));
        assert_eq!(flow.answers().get_all("a"), vec![s("y"), s("x"), s("z")]);
        assert!(flow.select(&s("a"), &s("x")));
        assert_eq!(flow.answers().get_all("a"), vec![s("y"), s("z")]);
    }

    #[test]
    fn input_text_replaces_the_single_choice_answer() {
        let mut flow = flow(vec![def("a")], None);
        flow.select(&s("a"), &s("x"));
        flow.set_text(&s("a"), s("mine"));
        assert_eq!(flow.answers().get_all("a"), vec![s("mine")]);
        flow.set_text(&s("a"), s("  "));
        assert!(flow.answers().get_all("a").is_empty());
        assert_eq!(flow.status("a"), QuestionnaireItemStatus::Unanswered);
    }

    #[test]
    fn input_text_joins_multiple_answers() {
        let mut flow = flow(vec![def("a").multiple(true)], None);
        flow.select(&s("a"), &s("x"));
        flow.set_text(&s("a"), s("mine"));
        assert_eq!(flow.answers().get_all("a"), vec![s("x"), s("mine")]);
    }

    #[test]
    fn status_follows_answers_and_skip() {
        let mut flow = flow(vec![def("a"), def("b")], None);
        assert_eq!(flow.status("a"), QuestionnaireItemStatus::Unanswered);
        flow.select(&s("a"), &s("x"));
        assert_eq!(flow.status("a"), QuestionnaireItemStatus::Answered);
        flow.skip();
        assert_eq!(flow.status("a"), QuestionnaireItemStatus::Skipped);
        flow.set_text(&s("a"), s("typed"));
        assert_eq!(flow.status("a"), QuestionnaireItemStatus::Answered);
        assert_eq!(flow.status("unknown"), QuestionnaireItemStatus::Unanswered);
    }

    #[test]
    fn answers_exclude_disabled_and_skipped_items() {
        let mut flow = flow(vec![def("a"), def("b").disabled(true), def("c")], None);
        flow.select(&s("a"), &s("x"));
        flow.select(&s("b"), &s("y"));
        flow.select(&s("c"), &s("z"));
        flow.active = Some(s("c"));
        flow.skip();
        let answers = flow.answers();
        assert_eq!(answers.get("a"), Some(s("x")));
        assert_eq!(answers.get("b"), None);
        assert_eq!(answers.status("b"), QuestionnaireItemStatus::Unanswered);
        assert_eq!(answers.get("c"), None);
        assert_eq!(answers.status("c"), QuestionnaireItemStatus::Skipped);
        assert!(answers.get_all("unknown").is_empty());
        assert_eq!(
            answers.status("unknown"),
            QuestionnaireItemStatus::Unanswered
        );
    }

    #[test]
    fn validity_follows_required_skip_and_answers() {
        let mut flow = flow(
            vec![
                def("req").required(true),
                def("opt"),
                def("off").disabled(true),
            ],
            None,
        );
        assert!(!flow.is_valid("req"));
        assert!(!flow.is_invalid("req"));
        assert!(!flow.is_valid("opt"));
        assert!(flow.is_valid("off"));
        flow.entry_mut(&s("req")).attempted = true;
        assert!(flow.is_invalid("req"));
        flow.select(&s("req"), &s("x"));
        assert!(flow.is_valid("req"));
        assert!(!flow.is_invalid("req"));
        flow.begin_item(&s("req"), true);
        assert!(!flow.is_valid("req"));
        assert!(flow.is_invalid("req"));
        flow.active = Some(s("opt"));
        flow.skip();
        assert!(flow.is_valid("opt"));
        flow.begin_item(&s("opt"), true);
        assert!(!flow.is_invalid("opt"));
        flow.begin_item(&s("off"), true);
        assert!(!flow.is_invalid("off"));
    }

    #[test]
    fn next_moves_to_the_next_enabled_item() {
        let mut flow = flow(
            vec![def("a").required(true), def("b").disabled(true), def("c")],
            None,
        );
        flow.next();
        assert_eq!(flow.active(), Some(&s("a")));
        assert!(flow.is_invalid("a"));
        flow.select(&s("a"), &s("x"));
        flow.next();
        assert_eq!(flow.active(), Some(&s("c")));
        flow.select(&s("c"), &s("x"));
        flow.next();
        assert_eq!(flow.active(), Some(&s("c")));
    }

    #[test]
    fn previous_moves_back_without_validation() {
        let mut flow = flow(three_required(), Some("c"));
        flow.previous();
        assert_eq!(flow.active(), Some(&s("b")));
        assert!(!flow.is_invalid("c"));
        flow.previous();
        flow.previous();
        assert_eq!(flow.active(), Some(&s("a")));
    }

    #[test]
    fn submit_opens_the_first_invalid_item() {
        let mut flow = flow(three_required(), Some("c"));
        flow.select(&s("a"), &s("x"));
        flow.select(&s("c"), &s("z"));
        assert_eq!(flow.submit(), None);
        assert_eq!(flow.active(), Some(&s("b")));
        assert!(flow.is_invalid("b"));
        flow.select(&s("b"), &s("y"));
        let answers = flow.submit().expect("every item is answered");
        assert_eq!(answers.get("b"), Some(s("y")));
        assert_eq!(flow.answers(), answers);
    }

    #[test]
    fn skip_clears_the_answers_and_moves_on() {
        let mut flow = flow(vec![def("a"), def("b").required(true)], None);
        flow.select(&s("a"), &s("x"));
        flow.set_text(&s("a"), s("typed"));
        assert!(!flow.skip());
        assert_eq!(flow.active(), Some(&s("b")));
        assert_eq!(flow.status("a"), QuestionnaireItemStatus::Skipped);
        assert!(flow.answers().get_all("a").is_empty());
        assert_eq!(flow.text("a"), s("typed"));
        assert!(!flow.skip());
        assert_eq!(flow.active(), Some(&s("b")));
    }

    #[test]
    fn skipping_the_last_item_submits() {
        let mut flow = flow(vec![def("a").required(true), def("b")], Some("b"));
        assert!(flow.skip());
        assert_eq!(flow.submit(), None);
        assert_eq!(flow.active(), Some(&s("a")));
    }

    #[test]
    fn actions_follow_position_and_required() {
        let cases = [
            (NavAction::Previous, true, false, true, false),
            (NavAction::Previous, false, false, true, true),
            (NavAction::Skip, false, false, true, false),
            (NavAction::Skip, false, false, false, true),
            (NavAction::Next, false, false, true, true),
            (NavAction::Next, false, true, true, false),
            (NavAction::Submit, false, false, true, false),
            (NavAction::Submit, false, true, true, true),
        ];
        for (action, first, last, required, expected) in cases {
            assert_eq!(
                visible(action, first, last, required),
                expected,
                "{action:?} first {first} last {last} required {required}"
            );
        }
        let flow = flow(vec![def("a").required(true), def("b")], None);
        assert_eq!(
            flow.position(),
            Some(Position {
                first: true,
                last: false,
                required: true
            })
        );
    }

    #[test]
    fn defaults_are_seeded_once() {
        let items = vec![
            def("single")
                .default_answers(["x", "y"])
                .default_text("note"),
            def("multi")
                .multiple(true)
                .default_answers(["x", "y"])
                .default_text("note"),
            def("text").default_text("note"),
        ];
        let mut flow = flow(items.clone(), None);
        assert_eq!(flow.answers().get_all("single"), vec![s("x")]);
        assert_eq!(flow.text("single"), s("note"));
        assert_eq!(
            flow.answers().get_all("multi"),
            vec![s("x"), s("y"), s("note")]
        );
        assert_eq!(flow.answers().get_all("text"), vec![s("note")]);
        flow.select(&s("single"), &s("z"));
        flow.sync(items, None);
        assert_eq!(flow.answers().get_all("single"), vec![s("z")]);
    }

    #[test]
    fn reset_restores_the_defaults() {
        let items = vec![
            def("a").required(true).default_answers(["x"]),
            def("b").default_text("note"),
        ];
        let mut flow = flow(items, Some("b"));
        flow.select(&s("a"), &s("y"));
        flow.next();
        flow.skip();
        flow.active = Some(s("a"));
        flow.entry_mut(&s("a")).attempted = true;
        flow.reset();
        assert_eq!(flow.active(), Some(&s("b")));
        assert_eq!(flow.answers().get_all("a"), vec![s("x")]);
        assert_eq!(flow.status("b"), QuestionnaireItemStatus::Answered);
        assert_eq!(flow.answers().get_all("b"), vec![s("note")]);
        assert!(!flow.entries[&s("a")].attempted);
    }

    #[test]
    fn disabled_items_are_left_out() {
        let mut flow = flow(vec![def("a"), def("b").disabled(true), def("c")], None);
        assert_eq!(flow.progress(), (1, 2));
        flow.select(&s("a"), &s("x"));
        flow.next();
        assert_eq!(flow.active(), Some(&s("c")));
        assert_eq!(flow.progress(), (2, 2));
        flow.previous();
        assert_eq!(flow.active(), Some(&s("a")));
        assert!(flow.submit().is_none());
        assert_eq!(flow.active(), Some(&s("c")));
        assert!(!flow.is_invalid("b"));
    }

    #[gpui::test]
    fn set_item_changes_the_active_item(cx: &mut TestAppContext) {
        let state = cx.new(QuestionnaireState::new);
        cx.update(|cx| {
            state.update(cx, |state, cx| {
                state.record(|flow| flow.sync(three_required(), None));
                state.set_item("c", cx);
                assert_eq!(state.item(), Some(s("c")));
                assert!(!state.flow().is_invalid("b"));
                state.record(|flow| flow.sync(three_required(), None));
                assert_eq!(state.item(), Some(s("c")));
            })
        });
    }

    #[test]
    fn stepped_wraps_around() {
        let values = [s("a"), s("b"), s("c")];
        assert_eq!(stepped(&values, None, true), Some(s("a")));
        assert_eq!(stepped(&values, None, false), Some(s("c")));
        assert_eq!(stepped(&values, Some(&s("a")), true), Some(s("b")));
        assert_eq!(stepped(&values, Some(&s("c")), true), Some(s("a")));
        assert_eq!(stepped(&values, Some(&s("a")), false), Some(s("c")));
        assert_eq!(stepped(&[], None, true), None);
    }
}
