use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn questionnaire_freeform() -> impl IntoElement {
    markup! {
        <Questionnaire
            w_full
            max_w={px(448.)}
            items={[QuestionnaireItemDefinition::new("approach").required(true)]}
            shortcuts={QuestionnaireShortcuts::Letters}
            on_submit={|answers, _, cx| {
                Toaster::add(
                    Toast::new().title("Approach selected").description(format!(
                        "Approach: {}",
                        answers.get("approach").unwrap_or("None".into()),
                    )),
                    cx,
                );
            }}
        >
            <QuestionnaireItem
                name="approach"
                title="How should the agent approach this refactor?"
                description="Choose a strategy or write a more specific instruction."
            >
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="incremental">"Make the smallest safe change"</QuestionnaireChoice>
                    <QuestionnaireChoice value="module">"Refactor one module at a time"</QuestionnaireChoice>
                    <QuestionnaireChoice value="rewrite">"Replace the implementation completely"</QuestionnaireChoice>
                    <QuestionnaireInput placeholder="Describe another approach…" />
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireActions>
                <QuestionnaireSubmit>"Use this approach"</QuestionnaireSubmit>
            </QuestionnaireActions>
        </Questionnaire>
    }
}
