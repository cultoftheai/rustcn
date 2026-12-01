use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn code_block_height() -> impl IntoElement {
    let logs = (0..40)
        .map(|index| {
            format!(
                "[{:02}] GET /api/chat 200 in {}ms",
                index + 1,
                12 + (index * 7) % 40
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    markup! {
        <div w_full max_w={px(448.)}>
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>"Logs"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value={logs.clone()} />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent max_h={px(192.)}>{logs}</CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
