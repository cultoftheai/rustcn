use std::time::Duration;

use gpui::{
    AnyElement, App, ClipboardItem, Context, FontWeight, IntoElement, Render, Task, Window, div,
    prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const REPLY: &str = "Install Dialog, then open it from the gear button in `site-header.tsx`.

```bash
npx shadcn@latest add dialog
```

Wrap the button in a `DialogTrigger` and put the settings form in `DialogContent`. Focus moves into the dialog when it opens, and **Esc** closes it.";

const CODE: &str = "npx shadcn@latest add dialog";

#[derive(Clone, Copy, PartialEq)]
enum Feedback {
    Like,
    Dislike,
}

#[derive(Clone, Copy)]
enum Span {
    Text,
    Code,
    Bold,
}

pub struct MessagePattern {
    copied: bool,
    copy_reset: Option<Task<()>>,
    feedback: Option<Feedback>,
}

impl MessagePattern {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            copied: false,
            copy_reset: None,
            feedback: None,
        }
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(REPLY.to_string()));
        self.copied = true;
        cx.notify();
        self.copy_reset = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            this.update(cx, |this, cx| {
                this.copied = false;
                cx.notify();
            })
            .ok();
        }));
    }

    fn toggle_feedback(&mut self, choice: Feedback, cx: &mut Context<Self>) {
        self.feedback = if self.feedback == Some(choice) {
            None
        } else {
            Some(choice)
        };
        cx.notify();
    }
}

impl Render for MessagePattern {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let copy_icon = if self.copied {
            IconName::Check
        } else {
            IconName::Copy
        };
        let copy_label = if self.copied { "Copied" } else { "Copy" };
        let liked = self.feedback == Some(Feedback::Like);
        let disliked = self.feedback == Some(Feedback::Dislike);
        markup! {
            <div flex flex_col w_full max_w={px(448.)} gap_8 py_6 text_size={cx.theme().text_sm}>
                <Message align={MessageAlign::End}>
                    <div flex flex_col w_full gap_2 items_end>
                        <Bubble align={BubbleAlign::End} variant={BubbleVariant::Muted}>
                            <BubbleContent>
                                "How do I add a settings dialog? It should open from the gear icon in the header."
                            </BubbleContent>
                        </Bubble>
                        <div flex items_center text_color={cx.theme().muted_foreground}>
                            {message_action(
                                "user-copy",
                                "Copy",
                                Button::new().child(Icon::new(IconName::Copy)),
                            )}
                            {message_action(
                                "user-edit",
                                "Edit",
                                Button::new().child(Icon::new(IconName::Pencil)),
                            )}
                        </div>
                    </div>
                </Message>
                <Message>
                    <div flex flex_col w_full gap_2>
                        <div flex flex_col w_full min_w_0 gap_4>
                            <div w_full>
                                {rich_text(
                                    &[
                                        (Span::Text, "Install Dialog, then open it from the gear button in "),
                                        (Span::Code, "site-header.tsx"),
                                        (Span::Text, "."),
                                    ],
                                    cx,
                                )}
                            </div>
                            <CodeBlock>
                                <CodeBlockHeader>
                                    <CodeBlockTitle>"bash"</CodeBlockTitle>
                                    <CodeBlockActions>
                                        <CodeBlockCopyButton value={CODE} />
                                    </CodeBlockActions>
                                </CodeBlockHeader>
                                <CodeBlockContent line_numbers=true>
                                    <CodeBlockLine>{CODE}</CodeBlockLine>
                                </CodeBlockContent>
                            </CodeBlock>
                            <div w_full>
                                {rich_text(
                                    &[
                                        (Span::Text, "Wrap the button in a "),
                                        (Span::Code, "DialogTrigger"),
                                        (Span::Text, " and put the settings form in "),
                                        (Span::Code, "DialogContent"),
                                        (Span::Text, ". Focus moves into the dialog when it opens, and "),
                                        (Span::Bold, "Esc"),
                                        (Span::Text, " closes it."),
                                    ],
                                    cx,
                                )}
                            </div>
                        </div>
                        <div flex items_center text_color={cx.theme().muted_foreground}>
                            {message_action(
                                "reply-copy",
                                copy_label,
                                Button::new()
                                    .on_click(cx.listener(|this, _, _, cx| this.copy(cx)))
                                    .child(Icon::new(copy_icon)),
                            )}
                            {message_action(
                                "reply-good",
                                "Good response",
                                Button::new()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_feedback(Feedback::Like, cx)
                                    }))
                                    .child(Icon::new(IconName::ThumbsUp).filled(liked)),
                            )}
                            {message_action(
                                "reply-bad",
                                "Bad response",
                                Button::new()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.toggle_feedback(Feedback::Dislike, cx)
                                    }))
                                    .child(Icon::new(IconName::ThumbsDown).filled(disliked)),
                            )}
                            {message_action(
                                "reply-retry",
                                "Retry",
                                Button::new().child(Icon::new(IconName::RefreshCcw)),
                            )}
                        </div>
                    </div>
                </Message>
            </div>
        }
    }
}

fn message_action(id: &'static str, label: &'static str, button: Button) -> Tooltip {
    Tooltip::new()
        .id(id)
        .trigger(
            button
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSmall),
        )
        .child(label)
}

fn rich_text(spans: &[(Span, &'static str)], cx: &App) -> impl IntoElement {
    markup! {
        <div flex flex_wrap items_center gap_x={px(3.5)}>
            for word in words(spans) {
                <div flex items_center>
                    for (span, text) in word {
                        {piece(span, text, cx)}
                    }
                </div>
            }
        </div>
    }
}

fn words(spans: &[(Span, &'static str)]) -> Vec<Vec<(Span, &'static str)>> {
    let mut words = Vec::new();
    let mut word = Vec::new();
    for &(span, text) in spans {
        let parts = match span {
            Span::Text => text.split(' ').collect(),
            _ => vec![text],
        };
        for (ix, part) in parts.into_iter().enumerate() {
            if ix > 0 && !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
            if !part.is_empty() {
                word.push((span, part));
            }
        }
    }
    words.push(word);
    words
}

fn piece(span: Span, text: &'static str, cx: &App) -> AnyElement {
    let theme = cx.theme();
    match span {
        Span::Text => div().child(text).into_any_element(),
        Span::Bold => div()
            .font_weight(FontWeight::SEMIBOLD)
            .child(text)
            .into_any_element(),
        Span::Code => div()
            .px_1()
            .py_0p5()
            .rounded(theme.radius_sm)
            .bg(theme.muted)
            .font_family(theme.font_mono.clone())
            .text_size(px(12.6))
            .line_height(px(16.))
            .child(text)
            .into_any_element(),
    }
}
