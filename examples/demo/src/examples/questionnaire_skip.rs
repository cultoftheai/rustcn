use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn questionnaire_skip() -> impl IntoElement {
    markup! {
        <Questionnaire
            w_full
            max_w={px(448.)}
            default_item="task"
            items={[
                QuestionnaireItemDefinition::new("task").required(true),
                QuestionnaireItemDefinition::new("constraints"),
                QuestionnaireItemDefinition::new("review").required(true),
            ]}
            on_submit={|answers, _, cx| {
                let constraints = if answers.status("constraints") == QuestionnaireItemStatus::Skipped {
                    "Skipped".into()
                } else {
                    answers.get("constraints").unwrap_or("None".into())
                };
                Toaster::add(
                    Toast::new().title("Agent brief submitted").description(format!(
                        "Task: {} · Constraints: {} · Review: {}",
                        answers.get("task").unwrap_or("None".into()),
                        constraints,
                        answers.get("review").unwrap_or("None".into()),
                    )),
                    cx,
                );
            }}
        >
            <QuestionnaireProgress />
            <QuestionnaireItem
                name="task"
                title="What kind of change is this?"
                description="Choose the category that best describes the work."
            >
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="feature">"New feature"</QuestionnaireChoice>
                    <QuestionnaireChoice value="fix">"Bug fix"</QuestionnaireChoice>
                    <QuestionnaireChoice value="refactor">"Refactor"</QuestionnaireChoice>
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireItem
                name="constraints"
                title="Are there any implementation constraints?"
                description="Answer if needed, or intentionally skip this question."
            >
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="no-dependencies">"Do not add dependencies"</QuestionnaireChoice>
                    <QuestionnaireChoice value="no-migrations">"Do not change the database"</QuestionnaireChoice>
                    <QuestionnaireChoice value="preserve-api">"Preserve the public API"</QuestionnaireChoice>
                    <QuestionnaireInput placeholder="Describe another constraint…" />
                </QuestionnaireChoices>
            </QuestionnaireItem>
            <QuestionnaireItem
                name="review"
                title="How should the work be reviewed?"
                description="Choose the checks the agent should complete before handoff."
            >
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="tests">"Run the test suite"</QuestionnaireChoice>
                    <QuestionnaireChoice value="diff">"Review the final diff"</QuestionnaireChoice>
                    <QuestionnaireChoice value="both">"Tests and diff review"</QuestionnaireChoice>
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireActions>
                <QuestionnairePrevious />
                <QuestionnaireSkip />
                <QuestionnaireNext>"Next"</QuestionnaireNext>
                <QuestionnaireSubmit>"Submit brief"</QuestionnaireSubmit>
            </QuestionnaireActions>
        </Questionnaire>
    }
}
