use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const SOURCES: [(&str, &str); 3] = [
    (
        "Install Astro | docs.astro.build",
        "https://docs.astro.build/en/install-and-setup/",
    ),
    (
        "create-astro | npmjs.com",
        "https://www.npmjs.com/package/create-astro",
    ),
    (
        "Settings: minimumReleaseAge | pnpm.io",
        "https://pnpm.io/settings#minimumreleaseage",
    ),
];

pub struct TraceSources {
    open: bool,
}

impl TraceSources {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: true }
    }
}

impl Render for TraceSources {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <div w_full max_w={px(384.)}>
                <TraceCollapsible
                    open={self.open}
                    on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                        this.open = open;
                        cx.notify();
                    })}
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>{Icon::new(IconName::Globe)}</TraceIcon>
                            <TraceTitle>{format!("Used {} sources", SOURCES.len())}</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>
                            for (ix, &(title, url)) in SOURCES.iter().enumerate() {
                                <TraceLine id={("source", ix)} on_click={move |_, _, cx| cx.open_url(url)}>
                                    <TraceIcon>{Icon::new(IconName::Globe)}</TraceIcon>
                                    <TraceTitle>{title}</TraceTitle>
                                    <TraceIcon>{Icon::new(IconName::ArrowUpRight)}</TraceIcon>
                                </TraceLine>
                            }
                        </Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </div>
        }
    }
}
