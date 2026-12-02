//! Window tests of `Questionnaire`.

use gpui::{
    AnyElement, Entity, SharedString, Styled, TestAppContext, VisualTestContext, div, prelude::*,
    px,
};
use rustcn::{
    Questionnaire, QuestionnaireActions, QuestionnaireAnswers, QuestionnaireChoice,
    QuestionnaireChoices, QuestionnaireError, QuestionnaireEvent, QuestionnaireInput,
    QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireItemStatus, QuestionnaireNext,
    QuestionnairePrevious, QuestionnaireProgress, QuestionnaireShortcuts, QuestionnaireState,
    QuestionnaireSubmit,
};

use crate::support::{Log, click, measure, open_window, target};

fn new_state(cx: &mut TestAppContext) -> Entity<QuestionnaireState> {
    cx.new(QuestionnaireState::new)
}

fn def(name: &'static str) -> QuestionnaireItemDefinition {
    QuestionnaireItemDefinition::new(name)
}

/// A clickable choice in a 100 by 40 box named after its value.
fn choice(value: &'static str) -> impl IntoElement {
    target(value, QuestionnaireChoice::new().value(value).child(value))
}

/// An action button that fills a 100 by 40 box.
fn action(selector: &'static str, action: impl Styled + IntoElement) -> impl IntoElement {
    target(selector, action.w(px(100.)).h(px(40.)))
}

/// A box around an element, as high as the element.
fn probe(selector: &'static str, element: impl IntoElement) -> AnyElement {
    div()
        .debug_selector(move || selector.into())
        .child(element)
        .into_any_element()
}

fn shown(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector)
        .is_some_and(|bounds| bounds.size.height > px(0.))
}

fn active_item(
    cx: &mut VisualTestContext,
    state: &Entity<QuestionnaireState>,
) -> Option<SharedString> {
    cx.update(|_, cx| state.read(cx).item())
}

fn answers(cx: &mut VisualTestContext, state: &Entity<QuestionnaireState>) -> QuestionnaireAnswers {
    cx.update(|_, cx| state.read(cx).answers())
}

/// Two items with two choices each ("first": a, b and an input; "second": c, d), a box
/// "pad" that focuses the questionnaire, and Previous, Next and Submit.
fn two_step(
    state: &Entity<QuestionnaireState>,
    items: [QuestionnaireItemDefinition; 2],
    shortcuts: QuestionnaireShortcuts,
    submitted: Log<QuestionnaireAnswers>,
) -> impl Fn(&mut gpui::Window, &mut gpui::Context<crate::support::Harness>) -> AnyElement + 'static
{
    let state = state.clone();
    move |_, _| {
        let submitted = submitted.clone();
        Questionnaire::new()
            .state(&state)
            .items(items.clone())
            .shortcuts(shortcuts)
            .on_submit(move |answers, _, _| submitted.borrow_mut().push(answers.clone()))
            .child(target("pad", div()))
            .child(
                QuestionnaireItem::new()
                    .name("first")
                    .child(
                        QuestionnaireChoices::new()
                            .child(choice("a"))
                            .child(choice("b"))
                            .child(target("input", QuestionnaireInput::new())),
                    )
                    .child(probe("first-error", QuestionnaireError::new())),
            )
            .child(
                QuestionnaireItem::new()
                    .name("second")
                    .child(probe("second-content", div().h(px(10.))))
                    .child(
                        QuestionnaireChoices::new()
                            .child(choice("c"))
                            .child(choice("d")),
                    ),
            )
            .child(
                QuestionnaireActions::new()
                    .child(action("previous", QuestionnairePrevious::new()))
                    .child(action("next", QuestionnaireNext::new()))
                    .child(action("submit", QuestionnaireSubmit::new())),
            )
            .into_any_element()
    }
}

fn required_pair() -> [QuestionnaireItemDefinition; 2] {
    [def("first").required(true), def("second").required(true)]
}

fn open_two_step<'a>(
    cx: &'a mut TestAppContext,
    state: &Entity<QuestionnaireState>,
    shortcuts: QuestionnaireShortcuts,
) -> (&'a mut VisualTestContext, Log<QuestionnaireAnswers>) {
    let submitted = Log::default();
    let build = two_step(state, required_pair(), shortcuts, submitted.clone());
    (open_window(cx, build), submitted)
}

#[gpui::test]
fn root_stacks_progress_item_and_actions_16px_apart(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Questionnaire::new()
            .items([def("only")])
            .child(probe("progress", QuestionnaireProgress::new()))
            .child(
                QuestionnaireItem::new()
                    .name("only")
                    .child(probe("content", div().h(px(10.)))),
            )
            .child(probe("actions", QuestionnaireActions::new()))
            .into_any_element()
    });
    let progress = cx.debug_bounds("progress").expect("progress");
    let content = cx.debug_bounds("content").expect("content");
    let actions = cx.debug_bounds("actions").expect("actions");
    assert_eq!(progress.size.height, px(16.));
    assert_eq!(content.top(), progress.bottom() + px(16.));
    assert_eq!(actions.top(), content.bottom() + px(16.));
}

#[gpui::test]
fn progress_is_at_least_113px_wide(cx: &mut TestAppContext) {
    let size = measure(cx, || {
        Questionnaire::new()
            .items([def("only")])
            .child(QuestionnaireProgress::new())
            .into_any_element()
    });
    assert_eq!(size.width, px(113.));
    assert_eq!(size.height, px(16.));
}

#[gpui::test]
fn only_the_active_item_is_rendered(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let (cx, _) = open_two_step(cx, &state, QuestionnaireShortcuts::None);
    assert!(cx.debug_bounds("second-content").is_none());
    assert!(cx.debug_bounds("a").is_some());
    click(cx, "a");
    click(cx, "next");
    assert!(cx.debug_bounds("second-content").is_some());
}

#[gpui::test]
fn progress_content_receives_current_and_total(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let calls: Log<(usize, usize)> = Log::default();
    let log = calls.clone();
    let inner = state.clone();
    let cx = open_window(cx, move |_, _| {
        let log = log.clone();
        Questionnaire::new()
            .state(&inner)
            .items([def("a"), def("b"), def("c")])
            .child(QuestionnaireProgress::new().content(move |current, total| {
                log.borrow_mut().push((current, total));
                div().into_any_element()
            }))
            .child(
                QuestionnaireItem::new()
                    .name("a")
                    .child(QuestionnaireChoices::new().child(choice("x"))),
            )
            .child(action("next", QuestionnaireNext::new()))
            .into_any_element()
    });
    assert_eq!(calls.borrow().last(), Some(&(1, 3)));
    click(cx, "x");
    click(cx, "next");
    assert_eq!(calls.borrow().last(), Some(&(2, 3)));
}

fn item_with_header(title: bool, description: bool) -> AnyElement {
    let item = QuestionnaireItem::new().name("only");
    let item = if title { item.title("Title") } else { item };
    let item = if description {
        item.description("Description")
    } else {
        item
    };
    Questionnaire::new()
        .items([def("only")])
        .child(probe(
            "item",
            item.child(probe("first-child", div().h(px(10.)))),
        ))
        .into_any_element()
}

#[gpui::test]
fn description_sits_right_below_the_title(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| item_with_header(true, true));
    let item = cx.debug_bounds("item").expect("item");
    let child = cx.debug_bounds("first-child").expect("child");
    assert_eq!(child.top() - item.top(), px(58.));
}

#[gpui::test]
fn children_sit_16px_below_a_title_alone(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| item_with_header(true, false));
    let item = cx.debug_bounds("item").expect("item");
    let child = cx.debug_bounds("first-child").expect("child");
    assert_eq!(child.top() - item.top(), px(38.));
}

#[gpui::test]
fn choices_are_8px_apart(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Questionnaire::new()
            .items([def("only")])
            .child(
                QuestionnaireItem::new().name("only").child(probe(
                    "choices",
                    QuestionnaireChoices::new()
                        .child(QuestionnaireChoice::new().value("a").child("A"))
                        .child(QuestionnaireChoice::new().value("b").child("B")),
                )),
            )
            .into_any_element()
    });
    let choices = cx.debug_bounds("choices").expect("choices");
    assert_eq!(choices.size.height, px(96.));
}

#[gpui::test]
fn choice_is_at_least_44px_high(cx: &mut TestAppContext) {
    let cx = open_window(cx, |_, _| {
        Questionnaire::new()
            .items([def("only")])
            .child(QuestionnaireItem::new().name("only").child(probe(
                "choice",
                QuestionnaireChoice::new().value("a").child("A"),
            )))
            .into_any_element()
    });
    let choice = cx.debug_bounds("choice").expect("choice");
    assert_eq!(choice.size.height, px(44.));
}

#[gpui::test]
fn clicking_a_choice_selects_only_it(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let (cx, _) = open_two_step(cx, &state, QuestionnaireShortcuts::None);
    click(cx, "a");
    click(cx, "b");
    assert_eq!(
        answers(cx, &state).get_all("first"),
        vec![SharedString::from("b")]
    );
}

#[gpui::test]
fn multiple_item_toggles_each_choice(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let submitted = Log::default();
    let items = [def("first").multiple(true), def("second")];
    let build = two_step(&state, items, QuestionnaireShortcuts::None, submitted);
    let cx = open_window(cx, build);
    click(cx, "b");
    click(cx, "a");
    assert_eq!(
        answers(cx, &state).get_all("first"),
        vec![SharedString::from("b"), SharedString::from("a")]
    );
    click(cx, "b");
    assert_eq!(
        answers(cx, &state).get_all("first"),
        vec![SharedString::from("a")]
    );
}

#[gpui::test]
fn typing_in_the_input_answers_the_item(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let (cx, _) = open_two_step(cx, &state, QuestionnaireShortcuts::None);
    click(cx, "a");
    click(cx, "input");
    cx.simulate_input("mine");
    assert_eq!(
        answers(cx, &state).get_all("first"),
        vec![SharedString::from("mine")]
    );
    click(cx, "b");
    assert_eq!(
        answers(cx, &state).get_all("first"),
        vec![SharedString::from("b")]
    );
}

#[gpui::test]
fn choosing_an_answer_emits_change(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let (cx, _) = open_two_step(cx, &state, QuestionnaireShortcuts::None);
    let events: Log<QuestionnaireEvent> = Log::default();
    let log = events.clone();
    cx.update(|_, cx| {
        cx.subscribe(&state, move |_, event: &QuestionnaireEvent, _| {
            log.borrow_mut().push(event.clone())
        })
        .detach()
    });
    click(cx, "a");
    click(cx, "a");
    click(cx, "input");
    cx.simulate_input("x");
    let change = QuestionnaireEvent::Change {
        item: "first".into(),
    };
    assert_eq!(*events.borrow(), vec![change.clone(), change]);
}

#[gpui::test]
fn next_on_an_unanswered_required_item_shows_the_error(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let (cx, _) = open_two_step(cx, &state, QuestionnaireShortcuts::None);
    assert!(!shown(cx, "first-error"));
    click(cx, "next");
    assert!(shown(cx, "first-error"));
    assert_eq!(active_item(cx, &state), Some("first".into()));
    click(cx, "a");
    assert!(!shown(cx, "first-error"));
}

#[gpui::test]
fn submit_reports_the_answers(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let (cx, submitted) = open_two_step(cx, &state, QuestionnaireShortcuts::None);
    click(cx, "a");
    click(cx, "next");
    click(cx, "submit");
    assert!(submitted.borrow().is_empty());
    click(cx, "d");
    click(cx, "submit");
    let submitted = submitted.borrow();
    assert_eq!(submitted.len(), 1);
    assert_eq!(submitted[0].get("first"), Some("a".into()));
    assert_eq!(submitted[0].get("second"), Some("d".into()));
}

#[gpui::test]
fn disabled_next_ignores_clicks(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let inner = state.clone();
    let cx = open_window(cx, move |_, _| {
        Questionnaire::new()
            .state(&inner)
            .items([def("a"), def("b")])
            .child(
                QuestionnaireItem::new()
                    .name("a")
                    .child(QuestionnaireChoices::new().child(choice("x"))),
            )
            .child(action("next", QuestionnaireNext::new().disabled(true)))
            .into_any_element()
    });
    click(cx, "x");
    click(cx, "next");
    assert_eq!(active_item(cx, &state), Some("a".into()));
}

#[gpui::test]
fn previous_sits_at_the_start_and_next_at_the_end(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let inner = state.clone();
    let cx = open_window(cx, move |_, _| {
        Questionnaire::new()
            .state(&inner)
            .items([def("a"), def("b"), def("c")])
            .default_item("b")
            .child(probe(
                "actions",
                QuestionnaireActions::new()
                    .child(QuestionnairePrevious::new().child(probe("previous", "Previous")))
                    .child(QuestionnaireNext::new().child(probe("next", "Next"))),
            ))
            .into_any_element()
    });
    let actions = cx.debug_bounds("actions").expect("actions");
    let previous = cx.debug_bounds("previous").expect("previous");
    let next = cx.debug_bounds("next").expect("next");
    assert_eq!(previous.left(), actions.left() + px(11.));
    assert_eq!(next.right(), actions.right() - px(11.));
    assert_eq!(actions.size.height, px(32.));
}

#[gpui::test]
fn externally_invalid_item_blocks_next(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let inner = state.clone();
    let cx = open_window(cx, move |_, _| {
        Questionnaire::new()
            .state(&inner)
            .items([def("a"), def("b")])
            .child(
                QuestionnaireItem::new()
                    .name("a")
                    .invalid(true)
                    .child(QuestionnaireChoices::new().child(choice("x")))
                    .child(probe("error", QuestionnaireError::new().child("Bad"))),
            )
            .child(action("next", QuestionnaireNext::new()))
            .into_any_element()
    });
    assert!(shown(cx, "error"));
    click(cx, "x");
    click(cx, "next");
    assert_eq!(active_item(cx, &state), Some("a".into()));
}

#[gpui::test]
fn letter_shortcut_selects_the_choice(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let (cx, _) = open_two_step(cx, &state, QuestionnaireShortcuts::Letters);
    click(cx, "pad");
    cx.simulate_keystrokes("b");
    assert_eq!(
        answers(cx, &state).get_all("first"),
        vec![SharedString::from("b")]
    );
    assert_eq!(active_item(cx, &state), Some("first".into()));
    cx.simulate_keystrokes("shift-a");
    assert_eq!(
        answers(cx, &state).get_all("first"),
        vec![SharedString::from("a")]
    );
}

#[gpui::test]
fn shortcuts_are_ignored_while_typing(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let (cx, _) = open_two_step(cx, &state, QuestionnaireShortcuts::Numbers);
    click(cx, "input");
    cx.simulate_keystrokes("1");
    assert_eq!(
        answers(cx, &state).get_all("first"),
        vec![SharedString::from("1")]
    );
    assert_eq!(
        cx.update(|_, cx| state.read(cx).status("first")),
        QuestionnaireItemStatus::Answered
    );
}

#[gpui::test]
fn enter_on_an_answered_item_moves_next(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let (cx, submitted) = open_two_step(cx, &state, QuestionnaireShortcuts::None);
    click(cx, "pad");
    cx.simulate_keystrokes("enter");
    assert_eq!(active_item(cx, &state), Some("first".into()));
    assert!(!shown(cx, "first-error"));
    click(cx, "a");
    cx.simulate_keystrokes("enter");
    assert_eq!(active_item(cx, &state), Some("second".into()));
    click(cx, "c");
    cx.simulate_keystrokes("enter");
    assert_eq!(submitted.borrow().len(), 1);
}

#[gpui::test]
fn secondary_enter_on_an_unanswered_item_shows_the_error(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let (cx, _) = open_two_step(cx, &state, QuestionnaireShortcuts::None);
    click(cx, "pad");
    cx.simulate_keystrokes("secondary-enter");
    assert!(shown(cx, "first-error"));
    assert_eq!(active_item(cx, &state), Some("first".into()));
}

#[gpui::test]
fn arrow_keys_move_between_items(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let (cx, _) = open_two_step(cx, &state, QuestionnaireShortcuts::None);
    click(cx, "pad");
    cx.simulate_keystrokes("right");
    assert_eq!(active_item(cx, &state), Some("first".into()));
    click(cx, "a");
    cx.simulate_keystrokes("right");
    assert_eq!(active_item(cx, &state), Some("second".into()));
    cx.simulate_keystrokes("left");
    assert_eq!(active_item(cx, &state), Some("first".into()));
}

#[gpui::test]
fn arrow_down_checks_the_next_choice(cx: &mut TestAppContext) {
    let state = new_state(cx);
    let (cx, _) = open_two_step(cx, &state, QuestionnaireShortcuts::None);
    click(cx, "pad");
    cx.simulate_keystrokes("down");
    assert_eq!(
        answers(cx, &state).get_all("first"),
        vec![SharedString::from("a")]
    );
    cx.simulate_keystrokes("down");
    assert_eq!(
        answers(cx, &state).get_all("first"),
        vec![SharedString::from("b")]
    );
    cx.simulate_keystrokes("down");
    assert_eq!(
        answers(cx, &state).get_all("first"),
        vec![SharedString::from("a")]
    );
    cx.simulate_keystrokes("up");
    assert_eq!(
        answers(cx, &state).get_all("first"),
        vec![SharedString::from("b")]
    );
}
