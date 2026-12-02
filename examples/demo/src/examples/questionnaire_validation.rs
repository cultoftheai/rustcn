use gpui::{
    App, Context, Entity, FontWeight, IntoElement, Render, SharedString, Window, div, prelude::*,
    px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct QuestionnaireValidation {
    questionnaire: Entity<QuestionnaireState>,
    detail_error: Option<SharedString>,
    audience_error: Option<SharedString>,
}

impl QuestionnaireValidation {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let questionnaire = cx.new(QuestionnaireState::new);
        questionnaire.update(cx, |state, cx| state.set_item("detail", cx));
        cx.subscribe(&questionnaire, |this, _, event: &QuestionnaireEvent, cx| {
            let QuestionnaireEvent::Change { item } = event;
            match item.as_ref() {
                "detail" => this.detail_error = None,
                "audience" => this.audience_error = None,
                _ => {}
            }
            cx.notify();
        })
        .detach();
        Self {
            questionnaire,
            detail_error: None,
            audience_error: None,
        }
    }

    fn validate(&mut self, answers: &QuestionnaireAnswers, cx: &mut Context<Self>) {
        let detail = answers.get("detail").unwrap_or_default();
        let audience = answers.get("audience").unwrap_or_default();
        if audience == "public" && detail == "summary" {
            self.detail_error =
                Some("Public answers need enough context. Choose a complete answer.".into());
            self.questionnaire
                .update(cx, |state, cx| state.set_item("detail", cx));
        } else {
            self.detail_error = None;
            self.audience_error = None;
            Toaster::add(
                Toast::new()
                    .title("Agent response configured")
                    .description(format!("Detail: {detail} · Audience: {audience}")),
                cx,
            );
        }
        cx.notify();
    }
}

fn progress() -> impl IntoElement {
    markup! {
        <QuestionnaireProgress
            min_w_0
            content={|current, total| format!("{current} / {total}").into_any_element()}
        />
    }
}

fn header(title: &'static str, description: &'static str, cx: &App) -> impl IntoElement {
    markup! {
        <div flex items_start gap_1 px_4>
            <div flex flex_col flex_1 min_w_0 gap_1>
                <div text_size={cx.theme().text_base} line_height={px(22.)} font_weight={FontWeight::MEDIUM}>
                    {title}
                </div>
                <div text_size={cx.theme().text_sm} line_height={px(20.)} text_color={cx.theme().muted_foreground}>
                    {description}
                </div>
            </div>
            <div flex_none>{progress()}</div>
        </div>
    }
}

fn error(message: &Option<SharedString>) -> QuestionnaireError {
    match message {
        Some(message) => QuestionnaireError::new().child(message.clone()),
        None => QuestionnaireError::new(),
    }
}

impl Render for QuestionnaireValidation {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Questionnaire
                w_full
                max_w={px(448.)}
                state={&self.questionnaire}
                items={[
                    QuestionnaireItemDefinition::new("detail").required(true),
                    QuestionnaireItemDefinition::new("audience").required(true),
                ]}
                on_submit={move |answers, _, cx| {
                    entity.update(cx, |this, cx| this.validate(answers, cx))
                }}
            >
                <Card w_full>
                    <QuestionnaireItem name="detail" invalid={self.detail_error.is_some()}>
                        {header("How much detail should the answer include?", "Choose the response depth.", cx)}
                        <div px_4>
                            <QuestionnaireChoices>
                                <QuestionnaireChoice value="summary">"Concise summary"</QuestionnaireChoice>
                                <QuestionnaireChoice value="complete">"Complete answer"</QuestionnaireChoice>
                            </QuestionnaireChoices>
                            {error(&self.detail_error)}
                        </div>
                    </QuestionnaireItem>
                    <QuestionnaireItem name="audience" invalid={self.audience_error.is_some()}>
                        {header("Who will read the answer?", "Public answers require complete context.", cx)}
                        <div px_4>
                            <QuestionnaireChoices>
                                <QuestionnaireChoice value="team">"My team"</QuestionnaireChoice>
                                <QuestionnaireChoice value="public">"Public audience"</QuestionnaireChoice>
                            </QuestionnaireChoices>
                            {error(&self.audience_error)}
                        </div>
                    </QuestionnaireItem>
                    <CardFooter>
                        <QuestionnaireActions>
                            <QuestionnairePrevious />
                            <QuestionnaireNext>"Next"</QuestionnaireNext>
                            <QuestionnaireSubmit>"Validate answers"</QuestionnaireSubmit>
                        </QuestionnaireActions>
                    </CardFooter>
                </Card>
            </Questionnaire>
        }
    }
}
