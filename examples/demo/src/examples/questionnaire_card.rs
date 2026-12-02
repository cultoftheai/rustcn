use gpui::{App, FontWeight, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn questionnaire_card(cx: &App) -> impl IntoElement {
    markup! {
        <Questionnaire
            w_full
            max_w={px(448.)}
            default_item="task"
            items={[
                QuestionnaireItemDefinition::new("task").required(true),
                QuestionnaireItemDefinition::new("output").required(true),
            ]}
            shortcuts={QuestionnaireShortcuts::Numbers}
            on_submit={|answers, _, cx| {
                Toaster::add(
                    Toast::new().title("Agent task created").description(format!(
                        "Task: {} · Handoff: {}",
                        answers.get("task").unwrap_or("None".into()),
                        answers.get("output").unwrap_or("None".into()),
                    )),
                    cx,
                );
            }}
        >
            <Card>
                <QuestionnaireItem name="task">
                    {header(
                        "What should the agent work on?",
                        "Choose the task that should be handled next.",
                        cx,
                    )}
                    <div px_4>
                        <QuestionnaireChoices>
                            <QuestionnaireChoice value="fix">"Fix the failing tests"</QuestionnaireChoice>
                            <QuestionnaireChoice value="refactor">"Refactor the data layer"</QuestionnaireChoice>
                            <QuestionnaireChoice value="docs">"Update the integration guide"</QuestionnaireChoice>
                        </QuestionnaireChoices>
                        <QuestionnaireError />
                    </div>
                </QuestionnaireItem>
                <QuestionnaireItem name="output">
                    {header(
                        "What should the final handoff include?",
                        "Pick the level of detail needed for review.",
                        cx,
                    )}
                    <div px_4>
                        <QuestionnaireChoices>
                            <QuestionnaireChoice value="summary">"Summary only"</QuestionnaireChoice>
                            <QuestionnaireChoice value="files">"Summary and changed files"</QuestionnaireChoice>
                            <QuestionnaireChoice value="review">"Full review handoff"</QuestionnaireChoice>
                        </QuestionnaireChoices>
                        <QuestionnaireError />
                    </div>
                </QuestionnaireItem>
                <CardFooter>
                    <QuestionnaireActions w_full>
                        <QuestionnairePrevious />
                        <QuestionnaireNext>"Next"</QuestionnaireNext>
                        <QuestionnaireSubmit>"Create task"</QuestionnaireSubmit>
                    </QuestionnaireActions>
                </CardFooter>
            </Card>
        </Questionnaire>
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
            <div flex_none>
                <QuestionnaireProgress />
            </div>
        </div>
    }
}
