use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const PATCH: &str = r#" export function Greeting({ name }: { name: string }) {
-  return <p>Hello, {name}</p>
+  return <p className="text-sm text-muted-foreground">
+    Hello, {name}!
+  </p>
 }"#;

fn variant(line: &str) -> CodeBlockLineVariant {
    if line.starts_with('+') {
        CodeBlockLineVariant::Added
    } else if line.starts_with('-') {
        CodeBlockLineVariant::Removed
    } else {
        CodeBlockLineVariant::Default
    }
}

pub fn code_block_diff() -> impl IntoElement {
    markup! {
        <div w_full max_w={px(448.)}>
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>"components/greeting.tsx"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value={PATCH} />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent>
                    for line in PATCH.lines() {
                        <CodeBlockLine variant={variant(line)}>{&line[1..]}</CodeBlockLine>
                    }
                </CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
