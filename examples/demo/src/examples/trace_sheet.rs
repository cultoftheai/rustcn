use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct TraceSheet {
    open: bool,
}

impl TraceSheet {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for TraceSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let theme = cx.theme();
        markup! {
            <div w_full max_w={px(384.)}>
                <Trace>
                    <TraceLine
                        on_click={cx.listener(|this, _, _, cx| {
                            this.open = true;
                            cx.notify();
                        })}
                    >
                        <TraceIcon>{Icon::new(IconName::FolderSearch)}</TraceIcon>
                        <TraceTitle>"Explored 4 files"</TraceTitle>
                        <TraceIcon>{Icon::new(IconName::ChevronRight)}</TraceIcon>
                    </TraceLine>
                </Trace>
                <Sheet
                    open={self.open}
                    title="Explored 4 files"
                    description="Files read while preparing the response."
                    on_close={move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    }}
                >
                    <div flex flex_col gap_2 px_6 font_family={theme.font_mono.clone()} text_size={theme.text_xs}>
                        <div>"apps/v4/lib/docs.ts"</div>
                        <div>"apps/v4/lib/components.ts"</div>
                        <div>"apps/v4/next.config.mjs"</div>
                        <div>"apps/v4/package.json"</div>
                    </div>
                </Sheet>
            </div>
        }
    }
}
