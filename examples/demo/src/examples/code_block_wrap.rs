use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const OUTPUT: &str = r#"Error: The model "anthropic/claude-sonnet-4.5" returned an error: Request too large. The prompt is 212,431 tokens and the context window is 200,000 tokens. Remove some messages or summarize the conversation and try again."#;

pub fn code_block_wrap() -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(448.)} flex_col gap_4>
            <CodeBlock>
                <CodeBlockContent>{OUTPUT}</CodeBlockContent>
            </CodeBlock>
            <CodeBlock>
                <CodeBlockContent wrap=true>{OUTPUT}</CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
