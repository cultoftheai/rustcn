use gpui::{Context, Entity, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct QuestionnaireConditional {
    questionnaire: Entity<QuestionnaireState>,
}

impl QuestionnaireConditional {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let questionnaire = cx.new(QuestionnaireState::new);
        cx.observe(&questionnaire, |_, _, cx| cx.notify()).detach();
        Self { questionnaire }
    }
}

impl Render for QuestionnaireConditional {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let runtime = self.questionnaire.read(cx).answers().get("runtime");
        let cloud = runtime.is_some_and(|runtime| runtime == "cloud");
        markup! {
            <Questionnaire
                w_full
                max_w={px(448.)}
                state={&self.questionnaire}
                default_item="runtime"
                items={[
                    QuestionnaireItemDefinition::new("runtime")
                        .required(true)
                        .default_answers(["local"]),
                    QuestionnaireItemDefinition::new("environment")
                        .required(true)
                        .disabled(!cloud),
                    QuestionnaireItemDefinition::new("approval").required(true),
                ]}
                on_submit={|answers, _, cx| {
                    Toaster::add(
                        Toast::new().title("Execution plan saved").description(format!(
                            "Runtime: {} · Environment: {} · Approval: {}",
                            answers.get("runtime").unwrap_or("None".into()),
                            answers.get("environment").unwrap_or("Not applicable".into()),
                            answers.get("approval").unwrap_or("None".into()),
                        )),
                        cx,
                    );
                }}
            >
                <QuestionnaireProgress />
                <QuestionnaireItem
                    name="runtime"
                    title="Where should the agent run?"
                    description="Cloud runs add an environment question to this flow."
                >
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="local">"Local workspace"</QuestionnaireChoice>
                        <QuestionnaireChoice value="cloud">"Cloud workspace"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="environment" title="Which cloud environment should it use?">
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="preview">"Preview"</QuestionnaireChoice>
                        <QuestionnaireChoice value="staging">"Staging"</QuestionnaireChoice>
                        <QuestionnaireChoice value="isolated">"Isolated sandbox"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="approval" title="When should the agent request approval?">
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="writes">"Before writing files"</QuestionnaireChoice>
                        <QuestionnaireChoice value="commands">"Before running commands"</QuestionnaireChoice>
                        <QuestionnaireChoice value="sensitive">"Only for sensitive actions"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnairePrevious />
                    <QuestionnaireNext>"Next"</QuestionnaireNext>
                    <QuestionnaireSubmit>"Save execution plan"</QuestionnaireSubmit>
                </QuestionnaireActions>
            </Questionnaire>
        }
    }
}
