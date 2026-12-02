use gpui::{Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct QuestionnaireControlled {
    questionnaire: Entity<QuestionnaireState>,
}

impl QuestionnaireControlled {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let questionnaire = cx.new(QuestionnaireState::new);
        questionnaire.update(cx, |state, cx| state.set_item("scope", cx));
        cx.observe(&questionnaire, |_, _, cx| cx.notify()).detach();
        Self { questionnaire }
    }
}

fn label(item: Option<&str>) -> &'static str {
    match item {
        Some("scope") => "Change scope",
        Some("checks") => "Verification",
        Some("output") => "Final output",
        _ => "",
    }
}

impl Render for QuestionnaireControlled {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let item = self.questionnaire.read(cx).item();
        markup! {
            <div relative flex flex_col w_full max_w={px(448.)} min_h={px(456.)}>
                <div
                    absolute
                    top_0
                    right_0
                    text_size={cx.theme().text_sm}
                    text_color={cx.theme().muted_foreground}
                >
                    {format!("Current checkpoint: {}", label(item.as_ref().map(|item| item.as_ref())))}
                </div>
                <Questionnaire
                    mt_auto
                    state={&self.questionnaire}
                    items={[
                        QuestionnaireItemDefinition::new("scope").required(true),
                        QuestionnaireItemDefinition::new("checks").required(true),
                        QuestionnaireItemDefinition::new("output").required(true),
                    ]}
                    on_submit={|answers, _, cx| {
                        Toaster::add(
                            Toast::new().title("Agent workflow configured").description(format!(
                                "Scope: {} · Verification: {} · Output: {}",
                                answers.get("scope").unwrap_or("None".into()),
                                answers.get("checks").unwrap_or("None".into()),
                                answers.get("output").unwrap_or("None".into()),
                            )),
                            cx,
                        );
                    }}
                >
                    <QuestionnaireProgress />
                    <QuestionnaireItem
                        name="scope"
                        title="What may the agent change?"
                        description="The host stores the active checkpoint while Questionnaire navigates."
                    >
                        <QuestionnaireChoices>
                            <QuestionnaireChoice value="component">"Only the target component"</QuestionnaireChoice>
                            <QuestionnaireChoice value="tests">"Component and related tests"</QuestionnaireChoice>
                            <QuestionnaireChoice value="feature">"The complete feature area"</QuestionnaireChoice>
                        </QuestionnaireChoices>
                        <QuestionnaireError />
                    </QuestionnaireItem>
                    <QuestionnaireItem name="checks" title="Which verification level should it use?">
                        <QuestionnaireChoices>
                            <QuestionnaireChoice value="targeted">"Targeted tests"</QuestionnaireChoice>
                            <QuestionnaireChoice value="package">"Package tests and typecheck"</QuestionnaireChoice>
                            <QuestionnaireChoice value="full">"Full workspace verification"</QuestionnaireChoice>
                        </QuestionnaireChoices>
                        <QuestionnaireError />
                    </QuestionnaireItem>
                    <QuestionnaireItem name="output" title="What should the agent return when finished?">
                        <QuestionnaireChoices>
                            <QuestionnaireChoice value="summary">"Concise summary"</QuestionnaireChoice>
                            <QuestionnaireChoice value="diff">"Summary with changed files"</QuestionnaireChoice>
                            <QuestionnaireChoice value="handoff">"Detailed implementation handoff"</QuestionnaireChoice>
                        </QuestionnaireChoices>
                        <QuestionnaireError />
                    </QuestionnaireItem>
                    <QuestionnaireActions>
                        <QuestionnairePrevious />
                        <QuestionnaireNext>"Next"</QuestionnaireNext>
                        <QuestionnaireSubmit>"Save workflow"</QuestionnaireSubmit>
                    </QuestionnaireActions>
                </Questionnaire>
            </div>
        }
    }
}
