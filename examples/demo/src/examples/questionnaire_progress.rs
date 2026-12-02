use gpui::{App, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn questionnaire_progress(cx: &App) -> impl IntoElement {
    let (primary, muted) = (cx.theme().primary, cx.theme().muted);
    markup! {
        <Questionnaire
            w_full
            max_w={px(448.)}
            default_item="scope"
            items={[
                QuestionnaireItemDefinition::new("scope").required(true),
                QuestionnaireItemDefinition::new("strategy").required(true),
                QuestionnaireItemDefinition::new("tests").required(true),
                QuestionnaireItemDefinition::new("delivery").required(true),
            ]}
            on_submit={|answers, _, cx| {
                Toaster::add(
                    Toast::new().title("Pull request plan ready").description(format!(
                        "Scope: {} · Commits: {} · Tests: {} · Delivery: {}",
                        answers.get("scope").unwrap_or("None".into()),
                        answers.get("strategy").unwrap_or("None".into()),
                        answers.get("tests").unwrap_or("None".into()),
                        answers.get("delivery").unwrap_or("None".into()),
                    )),
                    cx,
                );
            }}
        >
            <QuestionnaireProgress
                w_full
                content={move |current, total| {
                    markup! {
                        <div>
                            <div mb_2 flex gap_1p5>
                                for index in 0..total {
                                    <div
                                        h={px(6.)}
                                        flex_1
                                        rounded_full
                                        bg={if index < current { primary } else { muted }}
                                    />
                                }
                            </div>
                            {format!("Checkpoint {current} of {total}")}
                        </div>
                    }
                    .into_any_element()
                }}
            />
            <QuestionnaireItem name="scope" title="How large is the change?">
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="small">"Small patch"</QuestionnaireChoice>
                    <QuestionnaireChoice value="medium">"Feature-sized change"</QuestionnaireChoice>
                    <QuestionnaireChoice value="large">"Cross-package change"</QuestionnaireChoice>
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireItem name="strategy" title="How should commits be organized?">
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="single">"Single commit"</QuestionnaireChoice>
                    <QuestionnaireChoice value="logical">"Logical commits"</QuestionnaireChoice>
                    <QuestionnaireChoice value="squash">"Squash before review"</QuestionnaireChoice>
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireItem name="tests" title="Which tests should run?">
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="targeted">"Targeted tests"</QuestionnaireChoice>
                    <QuestionnaireChoice value="package">"Package suite"</QuestionnaireChoice>
                    <QuestionnaireChoice value="workspace">"Full workspace"</QuestionnaireChoice>
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireItem name="delivery" title="How should the work be delivered?">
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="patch">"Patch only"</QuestionnaireChoice>
                    <QuestionnaireChoice value="commit">"Committed locally"</QuestionnaireChoice>
                    <QuestionnaireChoice value="branch">"Push a review branch"</QuestionnaireChoice>
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireActions>
                <QuestionnairePrevious />
                <QuestionnaireNext>"Next"</QuestionnaireNext>
                <QuestionnaireSubmit>"Finish plan"</QuestionnaireSubmit>
            </QuestionnaireActions>
        </Questionnaire>
    }
}
