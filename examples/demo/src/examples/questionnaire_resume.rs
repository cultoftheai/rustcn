use gpui::{Context, Entity, IntoElement, Render, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct QuestionnaireResume {
    questionnaire: Entity<QuestionnaireState>,
}

impl QuestionnaireResume {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            questionnaire: cx.new(QuestionnaireState::new),
        }
    }
}

impl Render for QuestionnaireResume {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <Questionnaire
                w_full
                max_w={px(448.)}
                state={&self.questionnaire}
                default_item="verification"
                items={[
                    QuestionnaireItemDefinition::new("change")
                        .required(true)
                        .default_answers(["incremental"]),
                    QuestionnaireItemDefinition::new("verification")
                        .required(true)
                        .multiple(true)
                        .default_answers(["tests", "typecheck"]),
                    QuestionnaireItemDefinition::new("notes")
                        .default_text("Keep the existing public API stable."),
                ]}
                on_submit={|answers, _, cx| {
                    let verification = answers.get_all("verification").join(", ");
                    Toaster::add(
                        Toast::new().title("Draft updated").description(format!(
                            "Migration: {} · Verification: {} · Notes: {}",
                            answers.get("change").unwrap_or("None".into()),
                            if verification.is_empty() { "None".into() } else { verification },
                            answers.get("notes").unwrap_or("None".into()),
                        )),
                        cx,
                    );
                }}
            >
                <QuestionnaireProgress />
                <QuestionnaireItem
                    name="change"
                    title="What kind of migration is this?"
                    description="This answer was saved during the previous session."
                >
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="incremental">"Incremental migration"</QuestionnaireChoice>
                        <QuestionnaireChoice value="cutover">"Single cutover"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem
                    name="verification"
                    title="How should the migration be verified?"
                    description="These checks were selected during the previous session."
                >
                    <QuestionnaireChoices>
                        <QuestionnaireChoice value="tests">"Run migration tests"</QuestionnaireChoice>
                        <QuestionnaireChoice value="typecheck">"Run the typecheck"</QuestionnaireChoice>
                        <QuestionnaireChoice value="manual">"Perform a manual smoke test"</QuestionnaireChoice>
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem
                    name="notes"
                    title="Anything else the agent should remember?"
                    description="This note was saved with the draft."
                >
                    <QuestionnaireInput />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnairePrevious />
                    <Button
                        variant={ButtonVariant::Outline}
                        on_click={cx.listener(|this, _, _, cx| {
                            this.questionnaire.update(cx, |state, cx| state.reset(cx));
                            Toaster::add(Toast::new().title("Saved answers restored"), cx);
                        })}
                    >
                        "Reset changes"
                    </Button>
                    <QuestionnaireNext>"Next"</QuestionnaireNext>
                    <QuestionnaireSubmit>"Update draft"</QuestionnaireSubmit>
                </QuestionnaireActions>
            </Questionnaire>
        }
    }
}
