use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

struct File {
    path: &'static str,
    added: bool,
    additions: usize,
    deletions: usize,
    diff: &'static str,
}

const FILES: [File; 2] = [
    File {
        path: "app/login/page.tsx",
        added: false,
        additions: 2,
        deletions: 2,
        diff: r#"@@ -14,7 +14,7 @@ export default async function LoginPage({
   searchParams,
 }) {
   const { next } = await searchParams
-  const redirectTo =
-    next && next.startsWith("/") ? next : "/"
+  const redirectTo = safeRedirect(next)
+
   return <LoginForm redirectTo={redirectTo} />
 }"#,
    },
    File {
        path: "lib/auth/redirect.ts",
        added: true,
        additions: 7,
        deletions: 0,
        diff: r#"@@ -0,0 +1,7 @@
+export function safeRedirect(next: string | undefined) {
+  if (!next || !next.startsWith("/") || next.startsWith("//")) {
+    return "/"
+  }
+
+  return next
+}"#,
    },
];

pub struct TraceCommit {
    open: bool,
    sheet: Option<usize>,
}

impl TraceCommit {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: true,
            sheet: None,
        }
    }
}

impl Render for TraceCommit {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let close = cx.entity();
        let theme = cx.theme();
        let selected = &FILES[self.sheet.unwrap_or_default()];
        markup! {
            <div w_full max_w={px(384.)}>
                <Trace>
                    <TraceCollapsible
                        open={self.open}
                        on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                            this.open = open;
                            cx.notify();
                        })}
                    >
                        <TraceCollapsibleTrigger>
                            <TraceLine>
                                <TraceIcon>{Icon::new(IconName::GitCommitHorizontal)}</TraceIcon>
                                <TraceTitle>"Committed a1b2c3: Fix the login redirect"</TraceTitle>
                            </TraceLine>
                        </TraceCollapsibleTrigger>
                        <TraceCollapsibleContent>
                            <Trace>
                                for (ix, file) in FILES.iter().enumerate() {
                                    <TraceLine
                                        id={("file", ix)}
                                        on_click={cx.listener(move |this, _, _, cx| {
                                            this.sheet = Some(ix);
                                            cx.notify();
                                        })}
                                    >
                                        <TraceIcon>
                                            {Icon::new(if file.added { IconName::FilePlus } else { IconName::FilePen })}
                                        </TraceIcon>
                                        <TraceTitle>
                                            {format!("{} {}", if file.added { "Added" } else { "Edited" }, file.path)}
                                        </TraceTitle>
                                        <TraceDescription font_family={theme.font_mono.clone()}>
                                            {format!("+{} −{}", file.additions, file.deletions)}
                                        </TraceDescription>
                                        <TraceIcon>{Icon::new(IconName::ChevronRight)}</TraceIcon>
                                    </TraceLine>
                                }
                            </Trace>
                        </TraceCollapsibleContent>
                    </TraceCollapsible>
                </Trace>
                <Sheet
                    open={self.sheet.is_some()}
                    title=<div font_family={theme.font_mono.clone()}>{selected.path}</div>
                    description={format!("{} additions, {} deletions", selected.additions, selected.deletions)}
                    on_close={move |_, cx| {
                        close.update(cx, |this, cx| {
                            this.sheet = None;
                            cx.notify();
                        })
                    }}
                >
                    <CodeBlock mx_6 mb_6>
                        <CodeBlockContent>
                            for line in selected.diff.lines() {
                                if line.starts_with("@@") {
                                    <CodeBlockLine text_color={theme.muted_foreground}>{line}</CodeBlockLine>
                                } else {
                                    <CodeBlockLine variant={variant(line)}>{&line[1..]}</CodeBlockLine>
                                }
                            }
                        </CodeBlockContent>
                    </CodeBlock>
                </Sheet>
            </div>
        }
    }
}

fn variant(line: &str) -> CodeBlockLineVariant {
    if line.starts_with('+') {
        CodeBlockLineVariant::Added
    } else if line.starts_with('-') {
        CodeBlockLineVariant::Removed
    } else {
        CodeBlockLineVariant::Default
    }
}
