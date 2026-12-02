use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const RESULTS: [(&str, &str); 3] = [
    (
        "Caching build outputs",
        "https://nextjs.org/docs/app/guides/caching",
    ),
    (
        "Image optimization reference",
        "https://nextjs.org/docs/app/api-reference/components/image",
    ),
    (
        "Deploy hooks and cache keys",
        "https://vercel.com/docs/deploy-hooks",
    ),
];

pub struct TraceDialog {
    open: bool,
}

impl TraceDialog {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for TraceDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <div w_full max_w={px(384.)}>
                <Trace>
                    <TraceLine
                        on_click={cx.listener(|this, _, _, cx| {
                            this.open = true;
                            cx.notify();
                        })}
                    >
                        <TraceIcon>{Icon::new(IconName::Globe)}</TraceIcon>
                        <TraceTitle>"Searched the web for cache keys"</TraceTitle>
                        <TraceIcon>{Icon::new(IconName::ChevronRight)}</TraceIcon>
                    </TraceLine>
                </Trace>
                <Dialog
                    open={self.open}
                    title="Searched the web for cache keys"
                    description="Three results were used in the response."
                    on_close={move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    }}
                >
                    <Trace>
                        for (ix, &(title, url)) in RESULTS.iter().enumerate() {
                            <TraceLine id={("result", ix)} on_click={move |_, _, cx| cx.open_url(url)}>
                                <TraceIcon>{Icon::new(IconName::Globe)}</TraceIcon>
                                <TraceTitle>{title}</TraceTitle>
                                <TraceIcon>{Icon::new(IconName::ArrowUpRight)}</TraceIcon>
                            </TraceLine>
                        }
                    </Trace>
                </Dialog>
            </div>
        }
    }
}
