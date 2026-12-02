use gpui::{FontWeight, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn questionnaire_demo() -> impl IntoElement {
    markup! {
        <Questionnaire
            w_full
            max_w={px(448.)}
            default_item="direction"
            items={[
                QuestionnaireItemDefinition::new("direction").required(true),
                QuestionnaireItemDefinition::new("signals").multiple(true),
                QuestionnaireItemDefinition::new("timing").required(true),
            ]}
            shortcuts={QuestionnaireShortcuts::Letters}
            on_submit={|answers, _, cx| {
                let signals = answers.get_all("signals").join(", ");
                Toaster::add(
                    Toast::new().title("Agent plan saved").description(format!(
                        "Direction: {} · Progress signals: {} · Timing: {}",
                        answers.get("direction").unwrap_or("None".into()),
                        if signals.is_empty() { "None".into() } else { signals },
                        answers.get("timing").unwrap_or("None".into()),
                    )),
                    cx,
                );
            }}
        >
            <QuestionnaireProgress />
            <QuestionnaireItem
                name="direction"
                title="What should the agent build next?"
                description="Choose a direction or describe another task."
            >
                <QuestionnaireChoices>
                    <QuestionnaireChoice
                        value="tool-calls"
                        description="Show what the agent ran and what came back."
                    >
                        <div font_weight={FontWeight::MEDIUM}>"Tool call timeline"</div>
                    </QuestionnaireChoice>
                    <QuestionnaireChoice
                        value="approvals"
                        description="Ask before sensitive or destructive actions."
                    >
                        <div font_weight={FontWeight::MEDIUM}>"Approval checkpoints"</div>
                    </QuestionnaireChoice>
                    <QuestionnaireChoice
                        value="handoffs"
                        description="Make delegated work and results easier to follow."
                    >
                        <div font_weight={FontWeight::MEDIUM}>"Sub-agent handoffs"</div>
                    </QuestionnaireChoice>
                    <QuestionnaireInput placeholder="Describe another feature…" />
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireItem
                name="signals"
                title="What should every progress update include?"
                description="Select all that apply, or skip this question."
            >
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="progress">
                        <div font_weight={FontWeight::MEDIUM}>"Progress"</div>
                    </QuestionnaireChoice>
                    <QuestionnaireChoice value="decisions">
                        <div font_weight={FontWeight::MEDIUM}>"Decisions"</div>
                    </QuestionnaireChoice>
                    <QuestionnaireChoice value="risks">
                        <div font_weight={FontWeight::MEDIUM}>"Risks"</div>
                    </QuestionnaireChoice>
                    <QuestionnaireChoice value="next-step">
                        <div font_weight={FontWeight::MEDIUM}>"Next step"</div>
                    </QuestionnaireChoice>
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireItem
                name="timing"
                title="When should work begin?"
                description="Choose when the agent should begin the work."
            >
                <QuestionnaireChoices>
                    <QuestionnaireChoice value="now">
                        <div font_weight={FontWeight::MEDIUM}>"Start now"</div>
                    </QuestionnaireChoice>
                    <QuestionnaireChoice value="next-cycle">
                        <div font_weight={FontWeight::MEDIUM}>"Next development cycle"</div>
                    </QuestionnaireChoice>
                    <QuestionnaireChoice value="backlog">
                        <div font_weight={FontWeight::MEDIUM}>"Add it to the backlog"</div>
                    </QuestionnaireChoice>
                </QuestionnaireChoices>
                <QuestionnaireError />
            </QuestionnaireItem>
            <QuestionnaireActions>
                <QuestionnairePrevious />
                <QuestionnaireSkip />
                <QuestionnaireNext>"Next"</QuestionnaireNext>
                <QuestionnaireSubmit>"Save plan"</QuestionnaireSubmit>
            </QuestionnaireActions>
        </Questionnaire>
    }
}
