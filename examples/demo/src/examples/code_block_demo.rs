use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const CODE: &str = r#"import { streamText } from "ai"

export async function POST(request: Request) {
  const { messages } = await request.json()

  const result = streamText({
    model: "anthropic/claude-sonnet-4.5",
    system: "You are a helpful assistant. Answer in one short paragraph.",
    messages,
  })

  return result.toUIMessageStreamResponse()
}"#;

pub struct CodeBlockDemo {
    wrap: bool,
}

impl CodeBlockDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { wrap: false }
    }
}

impl Render for CodeBlockDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let wrap_color = if self.wrap { theme.foreground } else { muted };
        markup! {
            <div w_full max_w={px(512.)}>
                <CodeBlock>
                    <CodeBlockHeader>
                        <CodeBlockTitle icon={IconName::FileCode}>"app/api/chat/route.ts"</CodeBlockTitle>
                        <CodeBlockActions>
                            <Button
                                variant={ButtonVariant::Ghost}
                                size={ButtonSize::IconExtraSmall}
                                text_color={wrap_color}
                                on_click={cx.listener(|this, _, _, cx| {
                                    this.wrap = !this.wrap;
                                    cx.notify();
                                })}
                            >
                                {Icon::new(IconName::WrapText).size_3()}
                            </Button>
                            <Button
                                variant={ButtonVariant::Ghost}
                                size={ButtonSize::IconExtraSmall}
                                text_color={muted}
                                on_click={|_, _, cx| download(CODE, "route.ts", cx)}
                            >
                                {Icon::new(IconName::Download).size_3()}
                            </Button>
                            <CodeBlockCopyButton value={CODE} />
                        </CodeBlockActions>
                    </CodeBlockHeader>
                    <CodeBlockContent line_numbers=true wrap={self.wrap}>
                        for (index, line) in CODE.lines().enumerate() {
                            <CodeBlockLine
                                variant={if (5..=9).contains(&index) {
                                    CodeBlockLineVariant::Highlighted
                                } else {
                                    CodeBlockLineVariant::Default
                                }}
                            >
                                {line}
                            </CodeBlockLine>
                        }
                    </CodeBlockContent>
                </CodeBlock>
            </div>
        }
    }
}

fn download(value: &'static str, file_name: &'static str, cx: &mut App) {
    let directory = std::env::current_dir().unwrap_or_default();
    let path = cx.prompt_for_new_path(&directory, Some(file_name));
    cx.spawn(async move |_| {
        if let Ok(Ok(Some(path))) = path.await {
            std::fs::write(path, value).ok();
        }
    })
    .detach();
}
