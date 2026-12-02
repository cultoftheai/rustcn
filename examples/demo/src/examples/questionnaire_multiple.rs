use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn questionnaire_multiple() -> impl IntoElement {
    markup! {
        <Questionnaire
            w_full
            max_w={px(448.)}
            items={[QuestionnaireItemDefinition::new("context").multiple(true).required(true)]}
            shortcuts={QuestionnaireShortcuts::Letters}
            on_submit={|answers, _, cx| {
                let context = answers.get_all("context").join(", ");
                Toaster::add(
                    Toast::new().title("Context selected").description(format!(
                        "Context: {}",
                        if context.is_empty() { "None".into() } else { context },
                    )),
                    cx,
                );
            }}
        >
            <QuestionnaireItem
                name="context"
                title="What context should the agent inspect?"
                description="Select every source that may affect the implementation."
            >
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="source">"Relevant source files"</QuestionnaireChoice>
                    <QuestionnaireChoice value="tests">"Existing tests"</QuestionnaireChoice>
                    <QuestionnaireChoice value="docs">"Architecture documentation"</QuestionnaireChoice>
                    <QuestionnaireChoice value="history">"Recent commit history"</QuestionnaireChoice>
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireActions>
                <QuestionnaireSubmit>"Share context"</QuestionnaireSubmit>
            </QuestionnaireActions>
        </Questionnaire>
    }
}
