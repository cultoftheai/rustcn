use gpui::{Context, Entity, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct QuestionnaireNavigationState {
    questionnaire: Entity<QuestionnaireState>,
}

impl QuestionnaireNavigationState {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let questionnaire = cx.new(QuestionnaireState::new);
        cx.observe(&questionnaire, |_, _, cx| cx.notify()).detach();
        Self { questionnaire }
    }
}

impl Render for QuestionnaireNavigationState {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.questionnaire.read(cx);
        let item = state.item().unwrap_or("permission".into());
        let unanswered = state.status(&item) == QuestionnaireItemStatus::Unanswered;
        markup! {
            <Questionnaire
                w_full
                max_w={px(448.)}
                state={&self.questionnaire}
                items={[
                    QuestionnaireItemDefinition::new("permission").required(true),
                    QuestionnaireItemDefinition::new("verification").required(true),
                ]}
                on_submit={|answers, _, cx| {
                    Toaster::add(
                        Toast::new().title("Permissions saved").description(format!(
                            "Permission: {} · Verification: {}",
                            answers.get("permission").unwrap_or("None".into()),
                            answers.get("verification").unwrap_or("None".into()),
                        )),
                        cx,
                    );
                }}
            >
                <QuestionnaireProgress />
                <QuestionnaireItem
                    name="permission"
                    title="What may the agent modify?"
                    description="Next is intentionally disabled until an answer is selected."
                >
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="files">"Project files"</QuestionnaireChoice>
                        <QuestionnaireChoice value="tests">"Project files and tests"</QuestionnaireChoice>
                        <QuestionnaireChoice value="config">"Files, tests, and configuration"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="verification" title="What must pass before completion?">
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="tests">"Tests"</QuestionnaireChoice>
                        <QuestionnaireChoice value="types">"Tests and types"</QuestionnaireChoice>
                        <QuestionnaireChoice value="all">"Tests, types, and visual QA"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnairePrevious />
                    <QuestionnaireNext variant={ButtonVariant::Secondary} disabled={unanswered}>
                        "Next"
                    </QuestionnaireNext>
                    <QuestionnaireSubmit disabled={unanswered}>"Save permissions"</QuestionnaireSubmit>
                </QuestionnaireActions>
            </Questionnaire>
        }
    }
}
