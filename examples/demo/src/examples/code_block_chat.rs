use gpui::{App, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const CODE: &str = r#"import { streamText } from "ai"

export async function POST(request: Request) {
  const { messages } = await request.json()

  const result = streamText({
    model: "anthropic/claude-sonnet-4.5",
    messages,
  })

  return result.toUIMessageStreamResponse()
}"#;

pub fn code_block_chat(cx: &App) -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(448.)} flex_col gap_4 text_size={cx.theme().text_sm}>
            <Message align={MessageAlign::End}>
                <Bubble variant={BubbleVariant::Muted} align={BubbleAlign::End}>
                    <BubbleContent>"How do I stream a response?"</BubbleContent>
                </Bubble>
            </Message>
            <Message>
                <div flex flex_col gap_3>
                    "Create a route handler that returns the stream:"
                    <CodeBlock>
                        <CodeBlockHeader>
                            <CodeBlockTitle>"app/api/chat/route.ts"</CodeBlockTitle>
                            <CodeBlockActions>
                                <CodeBlockCopyButton value={CODE} />
                            </CodeBlockActions>
                        </CodeBlockHeader>
                        <CodeBlockContent>
                            for line in CODE.lines() {
                                <CodeBlockLine>{line}</CodeBlockLine>
                            }
                        </CodeBlockContent>
                    </CodeBlock>
                    "The client reads it with useChat."
                </div>
            </Message>
        </div>
    }
}
