use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const OUTPUT: &str = r#"$ pnpm add ai @ai-sdk/react zod
Progress: resolved 412, reused 398, downloaded 14, added 14, done
dependencies:
+ @ai-sdk/react 3.0.12
+ ai 6.0.12
+ zod 4.1.12
Done in 2.8s using pnpm v10.18.0"#;

pub fn code_block_floating_actions() -> impl IntoElement {
    markup! {
        <div w_full max_w={px(448.)}>
            <CodeBlock>
                <CodeBlockActions>
                    <CodeBlockCopyButton value={OUTPUT} />
                </CodeBlockActions>
                <CodeBlockContent>{OUTPUT}</CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
