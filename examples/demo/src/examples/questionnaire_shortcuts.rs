use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct QuestionnaireShortcutsExample {
    shortcuts: QuestionnaireShortcuts,
}

impl QuestionnaireShortcutsExample {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            shortcuts: QuestionnaireShortcuts::Letters,
        }
    }
}

fn mode_name(shortcuts: QuestionnaireShortcuts) -> &'static str {
    match shortcuts {
        QuestionnaireShortcuts::None => "none",
        QuestionnaireShortcuts::Letters => "letters",
        QuestionnaireShortcuts::Numbers => "numbers",
    }
}

impl Render for QuestionnaireShortcutsExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let mode = mode_name(self.shortcuts);
        markup! {
            <div relative flex flex_col w_full max_w={px(448.)} min_h={px(416.)}>
                <NativeSelect
                    absolute
                    top_0
                    right_0
                    value={mode}
                    on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                        this.shortcuts = match value.as_ref() {
                            "letters" => QuestionnaireShortcuts::Letters,
                            "numbers" => QuestionnaireShortcuts::Numbers,
                            _ => QuestionnaireShortcuts::None,
                        };
                        cx.notify();
                    })}
                >
                    <NativeSelectOption value="none">"No shortcuts"</NativeSelectOption>
                    <NativeSelectOption value="letters">"Letters"</NativeSelectOption>
                    <NativeSelectOption value="numbers">"Numbers"</NativeSelectOption>
                </NativeSelect>
                <Questionnaire
                    mt_auto
                    items={[QuestionnaireItemDefinition::new("action").required(true)]}
                    shortcuts={self.shortcuts}
                    on_submit={move |answers, _, cx| {
                        Toaster::add(
                            Toast::new().title("Next action selected").description(format!(
                                "Action: {} · Shortcuts: {}",
                                answers.get("action").unwrap_or("None".into()),
                                mode,
                            )),
                            cx,
                        );
                    }}
                >
                    <QuestionnaireItem
                        name="action"
                        title="What should the agent do next?"
                        description="Use the displayed shortcut or navigate with the keyboard."
                    >
                        <QuestionnaireChoices>
                            <QuestionnaireChoice value="inspect">"Inspect the implementation"</QuestionnaireChoice>
                            <QuestionnaireChoice value="tests">"Run the relevant tests"</QuestionnaireChoice>
                            <QuestionnaireChoice value="patch">"Prepare the patch"</QuestionnaireChoice>
                        </QuestionnaireChoices>
                        <QuestionnaireError />
                    </QuestionnaireItem>
                    <QuestionnaireActions>
                        <QuestionnaireSubmit>"Confirm action"</QuestionnaireSubmit>
                    </QuestionnaireActions>
                </Questionnaire>
            </div>
        }
    }
}
