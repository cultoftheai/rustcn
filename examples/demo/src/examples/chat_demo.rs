use std::{collections::HashMap, ops::Range, time::Duration};

use gpui::{
    AnyElement, App, AsyncApp, Context, Div, Entity, Font, FontWeight, IntoElement, Render,
    StyledText, Subscription, Task, TextRun, WeakEntity, Window, div, font, prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

#[derive(Clone, Copy)]
struct Turn {
    user: &'static str,
    reasoning: Option<&'static str>,
    command: &'static str,
    tool_millis: u64,
    output: &'static str,
    reply: &'static str,
}

const SCRIPT: [Turn; 3] = [
    Turn {
        user: "Add a dark mode toggle to the settings page.",
        reasoning: Some(
            "I need to know how themes are set up before I add a toggle. If next-themes is already in the layout, the toggle only has to call setTheme.",
        ),
        command: "rg -l ThemeProvider app",
        tool_millis: 800,
        output: "app/layout.tsx",
        reply: "next-themes is already set up in `app/layout.tsx`, so the toggle only has to call `setTheme`.

**Changes**

- Added `components/mode-toggle.tsx` with a Light and Dark option.
- Put `<ModeToggle />` next to the Appearance heading in `app/settings/page.tsx`.

```tsx
const { setTheme } = useTheme()
```
",
    },
    Turn {
        user: "Make it follow the system setting by default.",
        reasoning: Some(
            "The default theme lives on the ThemeProvider. I should check what it is set to now.",
        ),
        command: "rg -n defaultTheme app/layout.tsx",
        tool_millis: 800,
        output: "12:  <ThemeProvider attribute=\"class\" defaultTheme=\"light\">",
        reply: "It was set to `light`. I updated the `ThemeProvider` in `app/layout.tsx`:

```tsx
<ThemeProvider attribute=\"class\" defaultTheme=\"system\" enableSystem>
```

New visitors now get the theme from their OS. The toggle also has a **System** option, so anyone who picked Light or Dark can switch back.
",
    },
    Turn {
        user: "Run the build before I ship it.",
        reasoning: None,
        command: "pnpm build",
        tool_millis: 1600,
        output: "▲ Next.js 16.0.0\n\n✓ Compiled successfully in 4.2s\n✓ Linting and checking validity of types\n✓ Generating static pages (12/12)",
        reply: "The build passes, so it is ready to ship.

- Compiled in **4.2s**.
- No lint or type errors.
- Generated all **12** static pages.
",
    },
];

const FALLBACK: &str = "This demo only knows the scripted turns. Press reset to start over.";

enum ChatMessage {
    User(String),
    Assistant(Answer),
}

#[derive(Default)]
struct Answer {
    steps: Vec<Step>,
    text: String,
}

enum Step {
    Reasoning {
        text: String,
        running: bool,
    },
    Tool {
        command: &'static str,
        output: Option<&'static str>,
    },
}

#[derive(Clone, Copy)]
enum Span {
    Text,
    Code,
    Bold,
}

enum Block<'a> {
    Paragraph(String),
    List(Vec<&'a str>),
    Code { language: &'a str, code: String },
}

pub struct ChatDemo {
    messages: Vec<ChatMessage>,
    turn: usize,
    busy: bool,
    reply: Option<Task<()>>,
    open_steps: HashMap<(usize, usize), bool>,
    menu_open: bool,
    scroller: Entity<MessageScrollerState>,
    textarea: Entity<TextareaState>,
    _subscription: Subscription,
}

impl ChatDemo {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let textarea = cx.new(TextareaState::new);
        textarea.update(cx, |state, cx| state.set_text(SCRIPT[0].user, cx));
        let subscription = cx.subscribe(&textarea, |this, _, event, cx| match event {
            TextareaEvent::Change => cx.notify(),
            TextareaEvent::Submit => this.send(cx),
        });
        Self {
            messages: Vec::new(),
            turn: 0,
            busy: false,
            reply: None,
            open_steps: HashMap::new(),
            menu_open: false,
            scroller: cx.new(|_| MessageScrollerState::new()),
            textarea,
            _subscription: subscription,
        }
    }

    fn can_send(&self, cx: &Context<Self>) -> bool {
        !self.textarea.read(cx).text().trim().is_empty() && !self.busy
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        if !self.can_send(cx) {
            return;
        }
        let text = self.textarea.read(cx).text().trim().to_string();
        let turn = SCRIPT
            .get(self.turn)
            .filter(|turn| turn.user == text)
            .copied();
        self.messages.push(ChatMessage::User(text));
        self.busy = true;
        self.textarea.update(cx, |state, cx| state.set_text("", cx));
        self.reply = Some(cx.spawn(async move |this, cx| {
            play(this, turn, cx).await;
        }));
        cx.notify();
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        self.busy = false;
        let next = SCRIPT.get(self.turn).map_or("", |turn| turn.user);
        self.textarea
            .update(cx, |state, cx| state.set_text(next, cx));
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.messages = Vec::new();
        self.turn = 0;
        self.open_steps.clear();
        self.reply = None;
        self.scroller = cx.new(|_| MessageScrollerState::new());
        self.textarea
            .update(cx, |state, cx| state.set_text(SCRIPT[0].user, cx));
        cx.notify();
    }

    fn answer(&mut self) -> Option<&mut Answer> {
        match self.messages.last_mut() {
            Some(ChatMessage::Assistant(answer)) => Some(answer),
            _ => None,
        }
    }

    fn header(&self, cx: &mut Context<Self>) -> Div {
        let theme = cx.theme();
        markup! {
            <div flex items_start justify_between gap_4 p_8 pb_4>
                <div flex flex_col gap_1>
                    <div font_weight={FontWeight::MEDIUM}>"New Thread"</div>
                    <div text_size={theme.text_sm} text_color={theme.muted_foreground}>
                        "Ask the agent to change your code."
                    </div>
                </div>
                <Tooltip
                    trigger=<Button
                        variant={ButtonVariant::Outline}
                        size={ButtonSize::Icon}
                        disabled={self.busy}
                        on_click={cx.listener(|this, _, _, cx| this.reset(cx))}
                    >
                        {Icon::new(IconName::RotateCw)}
                    </Button>
                >
                    "Reset"
                </Tooltip>
            </div>
        }
    }

    fn thread(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.messages.is_empty() {
            return empty_thread().into_any_element();
        }
        let rows: Vec<MessageScrollerItem> = self
            .messages
            .iter()
            .enumerate()
            .map(|(index, message)| match message {
                ChatMessage::User(text) => user_row(index, text),
                ChatMessage::Assistant(answer) => self.assistant_row(index, answer, cx),
            })
            .collect();
        markup! {
            <MessageScroller state={&self.scroller}>
                <MessageScrollerContent px_8 py_0>{..rows}</MessageScrollerContent>
                <MessageScrollerButton />
            </MessageScroller>
        }
        .into_any_element()
    }

    fn assistant_row(
        &self,
        index: usize,
        answer: &Answer,
        cx: &mut Context<Self>,
    ) -> MessageScrollerItem {
        let steps: Vec<AnyElement> = answer
            .steps
            .iter()
            .enumerate()
            .map(|(step_index, step)| self.step_row((index, step_index), step, cx))
            .collect();
        let blocks = reply_blocks(index, &answer.text, cx);
        MessageScrollerItem::new()
            .message_id(format!("assistant-{index}"))
            .child(
                Message::new().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .w_full()
                        .min_w_0()
                        .when(!steps.is_empty(), |column| {
                            column.child(Trace::new().children(steps))
                        })
                        .when(!answer.text.is_empty(), |column| column.child(blocks)),
                ),
            )
    }

    fn step_row(&self, key: (usize, usize), step: &Step, cx: &mut Context<Self>) -> AnyElement {
        match step {
            Step::Reasoning { text, running } => {
                self.reasoning_row(key, text.clone(), *running, cx)
            }
            Step::Tool {
                command,
                output: Some(output),
            } => self.tool_row(key, command, output, cx),
            Step::Tool {
                command,
                output: None,
            } => running_tool_row(key, command),
        }
    }

    fn reasoning_row(
        &self,
        key: (usize, usize),
        text: String,
        running: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.open_steps.get(&key).copied().unwrap_or(running)}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open_steps.insert(key, open);
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger id={("step", step_id(key))}>
                    <TraceLine
                        id={("step-line", step_id(key))}
                        status={if running { TraceStatus::Running } else { TraceStatus::Done }}
                    >
                        <TraceIcon>
                            if running {
                                <Spinner id={("thinking", key.0)} />
                            } else {
                                {Icon::new(IconName::CircleCheck)}
                            }
                        </TraceIcon>
                        <TraceTitle>{if running { "Thinking" } else { "Thought" }}</TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>{text}</TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }

    fn tool_row(
        &self,
        key: (usize, usize),
        command: &str,
        output: &'static str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let view = cx.entity();
        markup! {
            <TraceCollapsible
                open={self.open_steps.get(&key).copied().unwrap_or(false)}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open_steps.insert(key, open);
                    cx.notify();
                })}
            >
                <TraceCollapsibleTrigger id={("step", step_id(key))}>
                    <TraceLine id={("step-line", step_id(key))}>
                        <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                        <TraceTitle>{format!("Ran {command}")}</TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <CodeBlock size={CodeBlockSize::Small}>
                        <CodeBlockContent id={("tool-output", step_id(key))} wrap=true max_h={px(256.)}>
                            for line in output.lines() {
                                <CodeBlockLine>{line}</CodeBlockLine>
                            }
                        </CodeBlockContent>
                    </CodeBlock>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any_element()
    }

    fn prompt(&self, cx: &mut Context<Self>) -> InputGroup {
        let menu = cx.entity();
        markup! {
            <InputGroup>
                <InputGroupTextarea
                    state={&self.textarea}
                    placeholder="Ask the agent..."
                    submit_on_enter={true}
                    min_h={px(56.)}
                />
                <InputGroupAddon align={InputGroupAddonAlign::BlockEnd} pt_1>
                    <DropdownMenu
                        open={self.menu_open}
                        on_open_change={move |open, _, cx| menu.update(cx, |this, cx| {
                            this.menu_open = open;
                            cx.notify();
                        })}
                        trigger=<InputGroupButton
                            variant={ButtonVariant::Outline}
                            size={InputGroupButtonSize::IconSmall}
                            expanded={self.menu_open}
                        >
                            {Icon::new(IconName::Plus)}
                        </InputGroupButton>
                    >
                        <DropdownMenuContent
                            side={DropdownMenuSide::Top}
                            align={DropdownMenuAlign::Start}
                            w={px(176.)}
                        >
                            <DropdownMenuItem>{Icon::new(IconName::Paperclip)} "Add Photos & Files"</DropdownMenuItem>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem>{Icon::new(IconName::Telescope)} "Deep Research"</DropdownMenuItem>
                            <DropdownMenuItem>{Icon::new(IconName::Globe)} "Web Search"</DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                    <InputGroupButton
                        variant={ButtonVariant::Primary}
                        size={InputGroupButtonSize::IconSmall}
                        ml_auto
                        disabled={!self.can_send(cx)}
                        on_click={cx.listener(|this, _, _, cx| this.send(cx))}
                    >
                        {Icon::new(IconName::ArrowUp)}
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        }
    }
}

impl Render for ChatDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = self.header(cx);
        let thread = self.thread(cx);
        let prompt = self.prompt(cx);
        markup! {
            <div relative flex flex_col gap_4 w_full>
                <div flex flex_col gap_4 w_full h={px(800.)}>
                    {header}
                    <div flex_1 min_h_0>{thread}</div>
                    <div p_8 pt_0>{prompt}</div>
                </div>
            </div>
        }
    }
}

fn empty_thread() -> Empty {
    markup! {
        <Empty h_full>
            <EmptyHeader>
                <EmptyMedia variant={EmptyMediaVariant::Icon}>
                    {Icon::new(IconName::MessageCircleDashed)}
                </EmptyMedia>
                <EmptyTitle>"What should we build?"</EmptyTitle>
                <EmptyDescription>
                    "The agent can read your code, run commands and make changes. Press send to start."
                </EmptyDescription>
            </EmptyHeader>
        </Empty>
    }
}

fn user_row(index: usize, text: &str) -> MessageScrollerItem {
    MessageScrollerItem::new()
        .message_id(format!("user-{index}"))
        .scroll_anchor(true)
        .child(
            Message::new().align(MessageAlign::End).child(
                Bubble::new()
                    .align(BubbleAlign::End)
                    .variant(BubbleVariant::Muted)
                    .child(BubbleContent::new().child(text.to_string())),
            ),
        )
}

fn running_tool_row(key: (usize, usize), command: &str) -> AnyElement {
    markup! {
        <TraceLine id={("step-line", step_id(key))} status={TraceStatus::Running}>
            <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
            <TraceTitle>{format!("Running {command}")}</TraceTitle>
        </TraceLine>
    }
    .into_any_element()
}

fn step_id((message, step): (usize, usize)) -> usize {
    message * 100 + step
}

fn reply_blocks(index: usize, text: &str, cx: &App) -> Div {
    let blocks: Vec<AnyElement> = blocks(text)
        .into_iter()
        .enumerate()
        .map(|(block_index, block)| match block {
            Block::Paragraph(text) => div().child(inline(&text, cx)).into_any_element(),
            Block::List(items) => list(&items, cx).into_any_element(),
            Block::Code { language, code } => {
                code_block(index * 100 + block_index, language, code).into_any_element()
            }
        })
        .collect();
    div()
        .flex()
        .flex_col()
        .gap_3()
        .w_full()
        .min_w_0()
        .children(blocks)
}

fn list(items: &[&str], cx: &App) -> Div {
    markup! {
        <div flex flex_col gap_1>
            for item in items {
                <div flex gap_2>
                    <div>"•"</div>
                    <div flex_1 min_w_0>{inline(item, cx)}</div>
                </div>
            }
        </div>
    }
}

fn code_block(id: usize, language: &str, code: String) -> CodeBlock {
    let title = if language.is_empty() {
        "text"
    } else {
        language
    };
    let lines: Vec<String> = code.lines().map(str::to_string).collect();
    markup! {
        <CodeBlock>
            <CodeBlockHeader>
                <CodeBlockTitle>{title.to_string()}</CodeBlockTitle>
                <CodeBlockActions>
                    <CodeBlockCopyButton id={("copy", id)} value={code} />
                </CodeBlockActions>
            </CodeBlockHeader>
            <CodeBlockContent id={("reply-code", id)} line_numbers=true>
                for line in lines {
                    <CodeBlockLine>{line}</CodeBlockLine>
                }
            </CodeBlockContent>
        </CodeBlock>
    }
}

fn blocks(text: &str) -> Vec<Block<'_>> {
    let mut blocks = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        if line.trim().is_empty() {
            continue;
        }
        if let Some(language) = line.strip_prefix("```") {
            let code: Vec<&str> = lines
                .by_ref()
                .take_while(|line| !line.starts_with("```"))
                .collect();
            blocks.push(Block::Code {
                language: language.trim(),
                code: code.join("\n"),
            });
            continue;
        }
        let mut group = vec![line];
        while let Some(next) =
            lines.next_if(|line| !line.trim().is_empty() && !line.starts_with("```"))
        {
            group.push(next);
        }
        blocks.push(text_block(group));
    }
    blocks
}

fn text_block(lines: Vec<&str>) -> Block<'_> {
    if lines.iter().all(|line| line.starts_with("- ")) {
        Block::List(lines.iter().map(|line| &line[2..]).collect())
    } else {
        Block::Paragraph(lines.join(" "))
    }
}

fn inline(text: &str, cx: &App) -> StyledText {
    let (plain, marks) = parse_inline(text);
    let mut runs = Vec::new();
    let mut start = 0;
    for (range, code) in marks {
        let span = if code { Span::Code } else { Span::Bold };
        runs.push(text_run(range.start - start, Span::Text, cx));
        runs.push(text_run(range.len(), span, cx));
        start = range.end;
    }
    runs.push(text_run(plain.len() - start, Span::Text, cx));
    runs.retain(|run| run.len > 0);
    StyledText::new(plain).with_runs(runs)
}

fn text_run(len: usize, span: Span, cx: &App) -> TextRun {
    let theme = cx.theme();
    let family = match span {
        Span::Code => theme.font_mono.clone(),
        Span::Text | Span::Bold => theme.font_sans.clone(),
    };
    let weight = match span {
        Span::Bold => FontWeight::SEMIBOLD,
        Span::Text | Span::Code => FontWeight::NORMAL,
    };
    TextRun {
        len,
        font: Font {
            weight,
            ..font(family)
        },
        color: theme.foreground,
        background_color: matches!(span, Span::Code).then_some(theme.muted),
        underline: None,
        strikethrough: None,
    }
}

fn parse_inline(text: &str) -> (String, Vec<(Range<usize>, bool)>) {
    let mut plain = String::new();
    let mut marks = Vec::new();
    let mut rest = text;
    while let Some((start, marker)) = next_marker(rest) {
        plain.push_str(&rest[..start]);
        let after = &rest[start + marker.len()..];
        let (inner, remaining, closed) = match after.find(marker) {
            Some(end) => (&after[..end], &after[end + marker.len()..], true),
            None => (after, "", false),
        };
        if closed {
            marks.push((plain.len()..plain.len() + inner.len(), marker == "`"));
        }
        plain.push_str(inner);
        rest = remaining;
    }
    plain.push_str(rest);
    (plain, marks)
}

fn next_marker(text: &str) -> Option<(usize, &'static str)> {
    ["**", "`"]
        .into_iter()
        .filter_map(|marker| text.find(marker).map(|start| (start, marker)))
        .min_by_key(|(start, _)| *start)
}

async fn play(this: WeakEntity<ChatDemo>, turn: Option<Turn>, cx: &mut AsyncApp) -> Option<()> {
    match turn {
        Some(turn) => play_turn(&this, turn, cx).await?,
        None => {
            update(&this, cx, |this| {
                this.messages
                    .push(ChatMessage::Assistant(Answer::default()))
            })?;
            stream_reply(&this, FALLBACK, cx).await?;
        }
    }
    this.update(cx, |this, cx| this.finish(cx)).ok()
}

async fn play_turn(this: &WeakEntity<ChatDemo>, turn: Turn, cx: &mut AsyncApp) -> Option<()> {
    wait(cx, 600).await;
    update(this, cx, |this| {
        this.messages
            .push(ChatMessage::Assistant(Answer::default()))
    })?;
    if let Some(reasoning) = turn.reasoning {
        stream_reasoning(this, reasoning, cx).await?;
        wait(cx, 400).await;
    }
    edit_answer(this, cx, |answer| {
        answer.steps.push(Step::Tool {
            command: turn.command,
            output: None,
        })
    })?;
    wait(cx, turn.tool_millis).await;
    edit_answer(this, cx, |answer| {
        if let Some(Step::Tool { output, .. }) = answer.steps.last_mut() {
            *output = Some(turn.output);
        }
    })?;
    wait(cx, 500).await;
    stream_reply(this, turn.reply, cx).await?;
    update(this, cx, |this| this.turn += 1)
}

async fn stream_reasoning(
    this: &WeakEntity<ChatDemo>,
    reasoning: &str,
    cx: &mut AsyncApp,
) -> Option<()> {
    edit_answer(this, cx, |answer| {
        answer.steps.push(Step::Reasoning {
            text: String::new(),
            running: true,
        })
    })?;
    for word in words(reasoning) {
        edit_answer(this, cx, |answer| {
            if let Some(Step::Reasoning { text, .. }) = answer.steps.last_mut() {
                text.push_str(word);
            }
        })?;
        wait(cx, 16).await;
    }
    edit_answer(this, cx, |answer| {
        if let Some(Step::Reasoning { running, .. }) = answer.steps.last_mut() {
            *running = false;
        }
    })
}

async fn stream_reply(this: &WeakEntity<ChatDemo>, reply: &str, cx: &mut AsyncApp) -> Option<()> {
    for word in words(reply) {
        edit_answer(this, cx, |answer| answer.text.push_str(word))?;
        wait(cx, 16).await;
    }
    Some(())
}

fn edit_answer(
    this: &WeakEntity<ChatDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut Answer),
) -> Option<()> {
    update(this, cx, |this| {
        if let Some(answer) = this.answer() {
            change(answer);
        }
    })
}

fn update(
    this: &WeakEntity<ChatDemo>,
    cx: &mut AsyncApp,
    change: impl FnOnce(&mut ChatDemo),
) -> Option<()> {
    this.update(cx, |this, cx| {
        change(this);
        cx.notify();
    })
    .ok()
}

async fn wait(cx: &mut AsyncApp, millis: u64) {
    cx.background_executor()
        .timer(Duration::from_millis(millis))
        .await;
}

fn words(text: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let mut start = 0;
    let mut after_space = false;
    for (index, character) in text.char_indices() {
        if character.is_whitespace() {
            after_space = true;
        } else if after_space {
            words.push(&text[start..index]);
            start = index;
            after_space = false;
        }
    }
    words.push(&text[start..]);
    words
}
