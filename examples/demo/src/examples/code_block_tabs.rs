use gpui::{Context, IntoElement, Render, SharedString, Window, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const FILES: [(&str, &str, &str); 3] = [
    (
        "route",
        "app/api/chat/route.ts",
        r#"import { streamText } from "ai"

export async function POST(request: Request) {
  const { messages } = await request.json()
  const result = streamText({ model: "anthropic/claude-sonnet-4.5", messages })

  return result.toUIMessageStreamResponse()
}"#,
    ),
    (
        "chat",
        "components/chat.tsx",
        r#""use client"

import { useChat } from "@ai-sdk/react"

export function Chat() {
  const { messages } = useChat()

  return <MessageList messages={messages} />
}"#,
    ),
    ("env", ".env.local", "AI_GATEWAY_API_KEY=your-api-key"),
];

pub struct CodeBlockTabs {
    value: SharedString,
}

impl CodeBlockTabs {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            value: "route".into(),
        }
    }
}

impl Render for CodeBlockTabs {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Tabs
                w_full
                max_w={px(448.)}
                value={self.value.clone()}
                on_change={move |value, _, cx| entity.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                })}
            >
                <TabsList>
                    for (id, title, _) in FILES {
                        <TabsTrigger value={id}>
                            {title.rsplit('/').next().unwrap_or_default()}
                        </TabsTrigger>
                    }
                </TabsList>
                for (ix, (id, title, code)) in FILES.into_iter().enumerate() {
                    <TabsContent value={id}>
                        <CodeBlock>
                            <CodeBlockHeader>
                                <CodeBlockTitle>{title}</CodeBlockTitle>
                                <CodeBlockActions>
                                    <CodeBlockCopyButton id={("code-block-tabs-copy", ix)} value={code} />
                                </CodeBlockActions>
                            </CodeBlockHeader>
                            <CodeBlockContent id={("code-block-tabs-content", ix)} line_numbers=true>
                                {code}
                            </CodeBlockContent>
                        </CodeBlock>
                    </TabsContent>
                }
            </Tabs>
        }
    }
}
