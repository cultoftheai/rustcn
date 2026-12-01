use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const CODE: &str = r#"export default {
  experimental: {
    reactCompiler: true,
    viewTransition: true,
  },
  images: {
    remotePatterns: [{ hostname: "avatars.githubusercontent.com" }],
  },
}"#;

const HIGHLIGHTED: [usize; 2] = [2, 3];

pub fn code_block_highlighted_lines() -> impl IntoElement {
    markup! {
        <div w_full max_w={px(448.)}>
            <CodeBlock>
                <CodeBlockContent line_numbers=true>
                    for (index, line) in CODE.lines().enumerate() {
                        <CodeBlockLine
                            variant={if HIGHLIGHTED.contains(&index) {
                                CodeBlockLineVariant::Highlighted
                            } else {
                                CodeBlockLineVariant::Default
                            }}
                        >
                            {line}
                        </CodeBlockLine>
                    }
                </CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
