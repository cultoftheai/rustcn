use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const OUTPUT: &str = r#"$ pnpm add ai @ai-sdk/react zod
Progress: resolved 412, reused 398, downloaded 14, added 14, done
Done in 2.8s using pnpm v10.18.0"#;

pub fn code_block_size() -> impl IntoElement {
    markup! {
        <div flex w_full max_w={px(448.)} flex_col gap_4>
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle icon={IconName::Terminal}>"Terminal"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value={OUTPUT} />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent wrap=true>{OUTPUT}</CodeBlockContent>
            </CodeBlock>
            <CodeBlock size={CodeBlockSize::Small}>
                <CodeBlockHeader>
                    <CodeBlockTitle icon={IconName::Terminal}>"Terminal"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value={OUTPUT} />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent wrap=true>{OUTPUT}</CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
