use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const OUTPUT: &str = r#"$ pnpm build
> next build

 ✓ Compiled successfully in 4.2s
 ✓ Generating static pages (12/12)

Route (app)                Size  First Load JS
┌ ○ /                    1.9 kB         112 kB
├ ○ /_not-found           993 B         103 kB
└ ƒ /api/chat             141 B         102 kB"#;

pub fn code_block_basic() -> impl IntoElement {
    markup! {
        <div w_full max_w={px(448.)}>
            <CodeBlock>
                <CodeBlockContent>{OUTPUT}</CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
