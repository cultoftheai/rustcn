use gpui::{
    Context, Entity, IntoElement, Render, SharedString, Subscription, Window, div, prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const SUGGESTIONS: [&str; 6] = [
    "Add a dark mode toggle",
    "Fix the failing build",
    "Write tests for the form",
    "Upgrade to Next.js 16",
    "Add a loading state",
    "Find unused dependencies",
];

const REPLIES: [&str; 6] = [
    "Added a ModeToggle to the site header. It calls setTheme from next-themes.",
    "The build failed on a missing import in app/page.tsx. I added it and the build passes.",
    "Added four tests in signup-form.test.tsx. They cover the empty, invalid and valid states.",
    "Ran the codemod and bumped next to 16. Two routes needed async params, so I updated them.",
    "Added a loading.tsx to the dashboard route. It shows skeletons while the data loads.",
    "Three packages are not imported anywhere: lodash, moment and classnames. Should I remove them?",
];

struct Turn {
    prompt: SharedString,
    reply: SharedString,
}

pub struct SuggestionDemo {
    textarea: Entity<TextareaState>,
    turn: Option<Turn>,
    _textarea_events: Subscription,
}

fn reply_for(prompt: &str) -> SharedString {
    SUGGESTIONS
        .iter()
        .position(|suggestion| *suggestion == prompt)
        .map_or("This demo only knows the suggestions. Pick one.", |ix| {
            REPLIES[ix]
        })
        .into()
}

impl SuggestionDemo {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let textarea = cx.new(TextareaState::new);
        let textarea_events = cx.subscribe(&textarea, |this, _, event, cx| match event {
            TextareaEvent::Change => cx.notify(),
            TextareaEvent::Submit => this.send_typed(cx),
        });
        Self {
            textarea,
            turn: None,
            _textarea_events: textarea_events,
        }
    }

    fn send(&mut self, prompt: SharedString, cx: &mut Context<Self>) {
        self.turn = Some(Turn {
            reply: reply_for(&prompt),
            prompt,
        });
        self.textarea.update(cx, |state, cx| state.set_text("", cx));
        cx.notify();
    }

    fn send_typed(&mut self, cx: &mut Context<Self>) {
        let text = self.textarea.read(cx).text().trim().to_string();
        if text.is_empty() {
            return;
        }
        self.send(text.into(), cx);
    }

    fn conversation(turn: &Turn) -> impl IntoElement {
        markup! {
            <div flex flex_col gap_4 mb_6>
                <Message align={MessageAlign::End}>
                    <Bubble align={BubbleAlign::End} variant={BubbleVariant::Muted}>
                        <BubbleContent>{turn.prompt.clone()}</BubbleContent>
                    </Bubble>
                </Message>
                <Message>
                    <div>{turn.reply.clone()}</div>
                </Message>
            </div>
        }
    }

    fn suggestions(&self, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <div id="suggestions" flex gap_2 overflow_x_scroll>
                for (ix, suggestion) in SUGGESTIONS.into_iter().enumerate() {
                    <Button
                        id={("suggestion", ix)}
                        variant={ButtonVariant::Outline}
                        size={ButtonSize::Small}
                        flex_none
                        on_click={cx.listener(move |this, _, _, cx| this.send(suggestion.into(), cx))}
                    >
                        {suggestion}
                    </Button>
                }
            </div>
        }
    }

    fn composer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let can_send = !self.textarea.read(cx).text().trim().is_empty();
        markup! {
            <InputGroup>
                <InputGroupTextarea
                    state={&self.textarea}
                    placeholder="Ask the agent to change your code..."
                    submit_on_enter={true}
                    p_3
                />
                <InputGroupAddon align={InputGroupAddonAlign::BlockEnd}>
                    <InputGroupButton
                        size={InputGroupButtonSize::IconSmall}
                        variant={ButtonVariant::Outline}
                        rounded_full
                    >
                        {Icon::new(IconName::Plus)}
                    </InputGroupButton>
                    <InputGroupButton
                        size={InputGroupButtonSize::IconSmall}
                        variant={ButtonVariant::Primary}
                        ml_auto
                        rounded_full
                        disabled={!can_send}
                        on_click={cx.listener(|this, _, _, cx| this.send_typed(cx))}
                    >
                        {Icon::new(IconName::ArrowUp)}
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        }
    }
}

impl Render for SuggestionDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        markup! {
            <div mx_auto w_full max_w={px(512.)} py_6 text_sm>
                if let Some(turn) = &self.turn {
                    {Self::conversation(turn)}
                }
                <div flex flex_col gap_2>
                    {self.suggestions(cx)}
                    <div>{self.composer(cx)}</div>
                </div>
            </div>
        }
    }
}
