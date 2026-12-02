use gpui::{App, Context, FontWeight, IntoElement, Render, Window, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct QuestionnaireDialog {
    open: bool,
}

impl QuestionnaireDialog {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

fn header(title: &'static str, description: &'static str, cx: &App) -> impl IntoElement {
    markup! {
        <div flex flex_col gap_2>
            <QuestionnaireProgress />
            <div text_size={cx.theme().text_base} line_height={relative(1.)} font_weight={FontWeight::MEDIUM}>
                {title}
            </div>
            <div text_size={cx.theme().text_sm} line_height={px(20.)} text_color={cx.theme().muted_foreground}>
                {description}
            </div>
        </div>
    }
}

impl Render for QuestionnaireDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (close, submitted, cancel) = (cx.entity(), cx.entity(), cx.entity());
        markup! {
            <div>
                <Button
                    variant={ButtonVariant::Outline}
                    on:click={cx.listener(|this, _, _, cx| {
                        this.open = true;
                        cx.notify();
                    })}
                >
                    "Open clarification"
                </Button>
                <Dialog
                    open={self.open}
                    on_close={move |_, cx| close.update(cx, |this, cx| {
                        this.open = false;
                        cx.notify();
                    })}
                >
                    <Questionnaire
                        default_item="scope"
                        items={[
                            QuestionnaireItemDefinition::new("scope").required(true),
                            QuestionnaireItemDefinition::new("tests").required(true),
                        ]}
                        on_submit={move |answers, _, cx| {
                            submitted.update(cx, |this, cx| {
                                this.open = false;
                                cx.notify();
                            });
                            Toaster::add(
                                Toast::new().title("Clarification sent").description(format!(
                                    "Scope: {} · Verification: {}",
                                    answers.get("scope").unwrap_or("None".into()),
                                    answers.get("tests").unwrap_or("None".into()),
                                )),
                                cx,
                            );
                        }}
                    >
                        <QuestionnaireItem name="scope">
                            {header(
                                "Which files are in scope?",
                                "Choose how broadly the agent can update the workspace.",
                                cx,
                            )}
                            <QuestionnaireChoices>
                                <QuestionnaireChoice value="component">"Component only"</QuestionnaireChoice>
                                <QuestionnaireChoice value="feature">"Complete feature directory"</QuestionnaireChoice>
                                <QuestionnaireChoice value="workspace">"Any related workspace file"</QuestionnaireChoice>
                            </QuestionnaireChoices>
                            <QuestionnaireError />
                        </QuestionnaireItem>
                        <QuestionnaireItem name="tests">
                            {header(
                                "How much verification is needed?",
                                "Choose the checks the agent should run before handoff.",
                                cx,
                            )}
                            <QuestionnaireChoices>
                                <QuestionnaireChoice value="targeted">"Targeted tests"</QuestionnaireChoice>
                                <QuestionnaireChoice value="package">"Package tests"</QuestionnaireChoice>
                                <QuestionnaireChoice value="full">"Full workspace verification"</QuestionnaireChoice>
                            </QuestionnaireChoices>
                            <QuestionnaireError />
                        </QuestionnaireItem>
                        <DialogFooter>
                            <Button
                                variant={ButtonVariant::Outline}
                                on_click={move |_, _, cx| cancel.update(cx, |this, cx| {
                                    this.open = false;
                                    cx.notify();
                                })}
                            >
                                "Cancel"
                            </Button>
                            <QuestionnaireActions>
                                <QuestionnairePrevious />
                                <QuestionnaireNext>"Next"</QuestionnaireNext>
                                <QuestionnaireSubmit>"Send answer"</QuestionnaireSubmit>
                            </QuestionnaireActions>
                        </DialogFooter>
                    </Questionnaire>
                </Dialog>
            </div>
        }
    }
}
