use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const CODE: &str = r#"{
  "name": "chat",
  "private": true,
  "scripts": {
    "dev": "next dev",
    "build": "next build"
  }
}"#;

pub fn code_block_line_numbers() -> impl IntoElement {
    markup! {
        <div w_full max_w={px(448.)}>
            <CodeBlock>
                <CodeBlockContent line_numbers=true>{CODE}</CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
