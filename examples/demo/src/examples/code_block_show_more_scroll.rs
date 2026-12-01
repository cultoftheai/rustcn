use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const CODE: &str = r#""use client"

import * as React from "react"
import { useChat } from "@ai-sdk/react"

import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"

export function Chat() {
  const [input, setInput] = React.useState("")
  const { messages, sendMessage, status } = useChat()

  return (
    <div className="flex flex-col gap-4">
      {messages.map((message) => (
        <div key={message.id}>
          {message.parts.map((part, index) =>
            part.type === "text" ? <p key={index}>{part.text}</p> : null
          )}
        </div>
      ))}
      <form
        onSubmit={(event) => {
          event.preventDefault()
          sendMessage({ text: input })
          setInput("")
        }}
      >
        <Input value={input} onChange={(event) => setInput(event.target.value)} />
        <Button disabled={status !== "ready"}>Send</Button>
      </form>
    </div>
  )
}"#;

pub struct CodeBlockShowMoreScroll {
    expanded: bool,
}

impl CodeBlockShowMoreScroll {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { expanded: false }
    }
}

impl Render for CodeBlockShowMoreScroll {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = CodeBlockContent::new()
            .line_numbers(true)
            .children(CODE.lines().map(|line| CodeBlockLine::new().child(line)));
        let (content, label, icon) = if self.expanded {
            (content.max_h(px(384.)), "Show less", IconName::ChevronUp)
        } else {
            (
                content.max_h(px(256.)).overflow_y_hidden(),
                "Show more",
                IconName::ChevronDown,
            )
        };
        markup! {
            <div w_full max_w={px(448.)}>
                <CodeBlock>
                    <CodeBlockHeader>
                        <CodeBlockTitle>"components/chat.tsx"</CodeBlockTitle>
                        <CodeBlockActions>
                            <CodeBlockCopyButton value={CODE} />
                        </CodeBlockActions>
                    </CodeBlockHeader>
                    {content}
                    <CodeBlockFooter justify_center>
                        <Button
                            variant={ButtonVariant::Ghost}
                            size={ButtonSize::ExtraSmall}
                            icon_start={icon}
                            on_click={cx.listener(|this, _, _, cx| {
                                this.expanded = !this.expanded;
                                cx.notify();
                            })}
                        >
                            {label}
                        </Button>
                    </CodeBlockFooter>
                </CodeBlock>
            </div>
        }
    }
}
