---
title: Questionnaire
description: A multi-step questionnaire with single-choice, multiple-choice, freeform, and skippable questions.
---

<ComponentPreview name="questionnaire_demo" min-height="560" padding="32" align="end" />

## Usage

```rust
use rustcn::{Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoices, QuestionnaireError, QuestionnaireInput, QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress, QuestionnaireSkip, QuestionnaireSubmit};
```

```rust
markup! {
    <Questionnaire
        items={[QuestionnaireItemDefinition::new("direction").required(true)]}
        on_submit={|answers, _, cx| {
            let direction = answers.get("direction");
        }}
    >
        <QuestionnaireProgress />
        <QuestionnaireItem
            name="direction"
            title="What should we prototype next?"
            description="Choose a direction or write your own."
        >
            <QuestionnaireChoices>
                <QuestionnaireChoice value="delegation">"Delegation"</QuestionnaireChoice>
                <QuestionnaireChoice value="questions">"Question prompts"</QuestionnaireChoice>
                <QuestionnaireInput placeholder="Type another answer…" />
            </QuestionnaireChoices>
            <QuestionnaireError />
        </QuestionnaireItem>
        <QuestionnaireActions>
            <QuestionnairePrevious />
            <QuestionnaireSkip />
            <QuestionnaireNext />
            <QuestionnaireSubmit />
        </QuestionnaireActions>
    </Questionnaire>
}
```

## Composition

A `Questionnaire` takes the ordered item definitions in `items` and holds its parts in any layout: `QuestionnaireProgress`, one `QuestionnaireItem` per definition with its `title`, `description`, a `QuestionnaireChoices` of `QuestionnaireChoice` and `QuestionnaireInput`, and a `QuestionnaireError`, then `QuestionnaireActions` with `QuestionnairePrevious`, `QuestionnaireSkip`, `QuestionnaireNext` and `QuestionnaireSubmit`.

```rust
Questionnaire::new()
    .items([QuestionnaireItemDefinition::new("direction")])
    .child(QuestionnaireProgress::new())
    .child(
        QuestionnaireItem::new()
            .name("direction")
            .title("Title")
            .description("Description")
            .child(
                QuestionnaireChoices::new()
                    .child(QuestionnaireChoice::new().value("a"))
                    .child(QuestionnaireInput::new()),
            )
            .child(QuestionnaireError::new()),
    )
    .child(
        QuestionnaireActions::new()
            .child(QuestionnairePrevious::new())
            .child(QuestionnaireSkip::new())
            .child(QuestionnaireNext::new())
            .child(QuestionnaireSubmit::new()),
    )
```

Questionnaire owns the ordered items, active item, answer state, validation, progress, and navigation. The containing page, card, dialog, or drawer owns close and cancellation behavior, persistence, transport, and branching.

## Multiple Selection

Use `multiple` on the item definition for an item that accepts more than one fixed answer.

<ComponentPreview name="questionnaire_multiple" min-height="420" padding="32" align="end" />

## Freeform Answer

Compose `QuestionnaireInput` with fixed choices when the user can provide another answer.

<ComponentPreview name="questionnaire_freeform" min-height="420" padding="32" align="end" />

## Explicit Skip

Add `QuestionnaireSkip` when an optional item may be intentionally left unanswered.

<ComponentPreview name="questionnaire_skip" min-height="520" padding="32" align="end" />

## Shortcuts

Assign a letter or number key to each answer with `shortcuts`.

<ComponentPreview name="questionnaire_shortcuts" min-height="480" padding="32" align="end" />

## Custom Validation

Combine controlled navigation with your own validation to return to an invalid item and present its error.

<ComponentPreview name="questionnaire_validation" min-height="520" padding="32" align="end" />

## Controlled

Keep a `QuestionnaireState` in your view to read and set the active item, such as returning to an invalid step.

<ComponentPreview name="questionnaire_controlled" min-height="520" padding="32" align="end" />

## Resume

Restore a saved active item and default answers, then reset changes back to that saved state.

<ComponentPreview name="questionnaire_resume" min-height="520" padding="32" align="end" />

## Conditional Items

Disable items that do not apply to the user's earlier answers.

<ComponentPreview name="questionnaire_conditional" min-height="520" padding="32" align="end" />

## Navigation State

Read the item status to disable navigation and restyle an action.

<ComponentPreview name="questionnaire_navigation_state" min-height="480" padding="32" align="end" />

## Custom Progress

Use the `content` attribute of `QuestionnaireProgress` to build a custom progress indicator.

<ComponentPreview name="questionnaire_progress" min-height="520" padding="32" align="end" />

## Animated Items

Animate the active item while keeping progress and navigation stationary. Set `animated=true` on each `QuestionnaireItem`: it fades in and slides up each time it becomes active.

<ComponentPreview name="questionnaire_animated" />

## Card

Compose Questionnaire with a `Card`: each item shows its question in the card header and its answers in the card content.

<ComponentPreview name="questionnaire_card" min-height="560" padding="32" align="end" />

## Dialog

Compose Questionnaire inside a Dialog while keeping cancellation and dismissal host-owned.

<ComponentPreview name="questionnaire_dialog" min-height="320" padding="32" align="end" />

## API Reference

| Attribute | Type | Default |
| --- | --- | --- |
| `Questionnaire::id` | `impl Into<ElementId>` | The call site |
| `Questionnaire::state` | `&Entity<QuestionnaireState>` | A state kept for the id |
| `Questionnaire::items` | `impl IntoIterator<Item = QuestionnaireItemDefinition>` | No items |
| `Questionnaire::default_item` | `impl Into<SharedString>` | The first enabled item |
| `Questionnaire::shortcuts` | `QuestionnaireShortcuts::None \| Letters \| Numbers` | `None` |
| `Questionnaire::on_submit` | `impl Fn(&QuestionnaireAnswers, &mut Window, &mut App) + 'static` | - |
| `QuestionnaireItemDefinition::new` | `impl Into<SharedString>` | - |
| `.required` | `bool` | `false` |
| `.multiple` | `bool` | `false` |
| `.disabled` | `bool` | `false` |
| `.default_answers` | `impl IntoIterator<Item = impl Into<SharedString>>` | No answers |
| `.default_text` | `impl Into<SharedString>` | Empty |
| `QuestionnaireState::item` | `Option<SharedString>` | - |
| `QuestionnaireState::set_item` | `impl Into<SharedString>` | - |
| `QuestionnaireState::status` | `QuestionnaireItemStatus` | `Unanswered` |
| `QuestionnaireState::answers` | `QuestionnaireAnswers` | - |
| `QuestionnaireState::reset` | - | - |
| `QuestionnaireAnswers::get` | `Option<SharedString>` | `None` |
| `QuestionnaireAnswers::get_all` | `Vec<SharedString>` | Empty |
| `QuestionnaireAnswers::status` | `QuestionnaireItemStatus` | `Unanswered` |
| `QuestionnaireProgress::content` | `impl Fn(usize, usize) -> AnyElement + 'static` | "Question {current} of {total}" |
| `QuestionnaireItem::name` | `impl Into<SharedString>` | Empty |
| `QuestionnaireItem::title` | `impl IntoElement` | - |
| `QuestionnaireItem::description` | `impl IntoElement` | - |
| `QuestionnaireItem::invalid` | `bool` | `false` |
| `QuestionnaireItem::animated` | `bool` | `false` |
| `QuestionnaireChoice::value` | `impl Into<SharedString>` | Empty |
| `QuestionnaireChoice::description` | `impl IntoElement` | - |
| `QuestionnaireInput::placeholder` | `impl Into<SharedString>` | Empty |
| `QuestionnairePrevious::id`, `QuestionnaireSkip::id`, `QuestionnaireNext::id`, `QuestionnaireSubmit::id` | `impl Into<ElementId>` | The call site |
| `QuestionnairePrevious::variant`, `QuestionnaireSkip::variant` | `ButtonVariant` | `Outline` |
| `QuestionnaireNext::variant`, `QuestionnaireSubmit::variant` | `ButtonVariant` | `Primary` |
| `QuestionnairePrevious::size`, `QuestionnaireSkip::size`, `QuestionnaireNext::size`, `QuestionnaireSubmit::size` | `ButtonSize` | `Medium` |
| `QuestionnairePrevious::disabled`, `QuestionnaireSkip::disabled`, `QuestionnaireNext::disabled`, `QuestionnaireSubmit::disabled` | `bool` | `false` |
