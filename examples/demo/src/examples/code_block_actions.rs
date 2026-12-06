use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const OUTPUT: &str = r#"$ pnpm lint
apps/web/components/message-list.tsx
  18:22  error  'messages' is possibly 'undefined'. Add a guard before calling map  @typescript-eslint/no-unsafe-call
  42:7   warning  React Hook React.useEffect has a missing dependency: 'scrollToBottom'  react-hooks/exhaustive-deps

✖ 2 problems (1 error, 1 warning)"#;

pub struct CodeBlockActionsExample {
    wrap: bool,
}

impl CodeBlockActionsExample {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { wrap: true }
    }
}

impl Render for CodeBlockActionsExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let wrap_color = if self.wrap { theme.foreground } else { muted };
        markup! {
            <div w_full max_w={px(448.)}>
                <CodeBlock>
                    <CodeBlockHeader>
                        <CodeBlockTitle icon={IconName::Terminal}>"Terminal"</CodeBlockTitle>
                        <CodeBlockActions>
                            <Button
                                variant={ButtonVariant::Ghost}
                                size={ButtonSize::IconExtraSmall}
                                text_color={wrap_color}
                                on_click={cx.listener(|this, _, _, cx| {
                                    this.wrap = !this.wrap;
                                    cx.notify();
                                })}
                            >
                                {Icon::new(IconName::WrapText).size_3()}
                            </Button>
                            <Button
                                variant={ButtonVariant::Ghost}
                                size={ButtonSize::IconExtraSmall}
                                text_color={muted}
                                on_click={|_, _, cx| download(OUTPUT, "lint.log", cx)}
                            >
                                {Icon::new(IconName::Download).size_3()}
                            </Button>
                            <CodeBlockCopyButton value={OUTPUT} />
                        </CodeBlockActions>
                    </CodeBlockHeader>
                    <CodeBlockContent wrap={self.wrap}>{OUTPUT}</CodeBlockContent>
                </CodeBlock>
            </div>
        }
    }
}

fn download(value: &'static str, file_name: &'static str, cx: &mut App) {
    let directory = std::env::current_dir().unwrap_or_default();
    let path = cx.prompt_for_new_path(&directory, Some(file_name));
    cx.spawn(async move |_| {
        if let Ok(Ok(Some(path))) = path.await {
            std::fs::write(path, value).ok();
        }
    })
    .detach();
}
