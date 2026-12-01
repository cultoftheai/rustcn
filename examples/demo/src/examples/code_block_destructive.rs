use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const ERROR: &str = r#"TypeError: Cannot read properties of undefined (reading 'map')
    at MessageList (components/message-list.tsx:18:22)
    at renderWithHooks (react-dom.development.js:16305:18)"#;

pub fn code_block_destructive() -> impl IntoElement {
    markup! {
        <div w_full max_w={px(448.)}>
            <CodeBlock variant={CodeBlockVariant::Destructive}>
                <CodeBlockHeader>
                    <CodeBlockTitle>"Error"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value={ERROR} />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent wrap=true>{ERROR}</CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
