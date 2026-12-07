use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn questionnaire_animated() -> impl IntoElement {
    markup! {
        <Questionnaire
            w_full
            max_w={px(448.)}
            default_item="task"
            items={[
                QuestionnaireItemDefinition::new("task").required(true),
                QuestionnaireItemDefinition::new("review").required(true),
                QuestionnaireItemDefinition::new("delivery").required(true),
            ]}
            on_submit={|answers, _, cx| {
                Toaster::add(
                    Toast::new().title("Agent workflow saved").description(format!(
                        "Task: {} · Review: {} · Delivery: {}",
                        answers.get("task").unwrap_or("None".into()),
                        answers.get("review").unwrap_or("None".into()),
                        answers.get("delivery").unwrap_or("None".into()),
                    )),
                    cx,
                );
            }}
        >
            <QuestionnaireProgress />
            <QuestionnaireItem
                name="task"
                animated=true
                title="What should the agent do?"
                description="Choose the task for this run."
            >
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="implement">"Implement the requested change"</QuestionnaireChoice>
                    <QuestionnaireChoice value="debug">"Debug the current behavior"</QuestionnaireChoice>
                    <QuestionnaireChoice value="review">"Review the implementation"</QuestionnaireChoice>
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireItem
                name="review"
                animated=true
                title="How should the work be reviewed?"
                description="Select the verification depth."
            >
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="targeted">"Targeted checks"</QuestionnaireChoice>
                    <QuestionnaireChoice value="complete">"Complete test suite"</QuestionnaireChoice>
                    <QuestionnaireChoice value="manual">"Tests and manual QA"</QuestionnaireChoice>
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireItem
                name="delivery"
                animated=true
                title="How should the result be delivered?"
                description="Choose the final handoff format."
            >
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="summary">"Concise summary"</QuestionnaireChoice>
                    <QuestionnaireChoice value="diff">"Summary and changed files"</QuestionnaireChoice>
                    <QuestionnaireChoice value="handoff">"Detailed review handoff"</QuestionnaireChoice>
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireActions>
                <QuestionnairePrevious />
                <QuestionnaireNext>"Next"</QuestionnaireNext>
                <QuestionnaireSubmit>"Save workflow"</QuestionnaireSubmit>
            </QuestionnaireActions>
        </Questionnaire>
    }
}
