use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const COMMAND: &str = "pnpm add ai @ai-sdk/react zod";

const OUTPUT: &str = r#"$ pnpm add ai @ai-sdk/react zod
Packages: +14
Progress: resolved 412, reused 398, downloaded 14, added 14, done
Done in 2.8s using pnpm v10.18.0"#;

pub fn code_block_header() -> impl IntoElement {
    markup! {
        <div w_full max_w={px(448.)}>
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle icon={IconName::Terminal}>"Terminal"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value={COMMAND} />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent>{OUTPUT}</CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
