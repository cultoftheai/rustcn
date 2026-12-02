use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn trace_link() -> impl IntoElement {
    markup! {
        <Trace max_w={px(384.)}>
            <TraceLine on_click={|_, _, _| {}}>
                <TraceIcon>{Icon::new(IconName::FileText)}</TraceIcon>
                <TraceTitle>"Read apps/v4/lib/docs.ts"</TraceTitle>
                <TraceIcon>{Icon::new(IconName::ChevronRight)}</TraceIcon>
            </TraceLine>
            <TraceLine on_click={|_, _, cx| cx.open_url("https://docs.astro.build/en/install-and-setup/")}>
                <TraceIcon>{Icon::new(IconName::Globe)}</TraceIcon>
                <TraceTitle>"Install Astro | docs.astro.build"</TraceTitle>
                <TraceIcon>{Icon::new(IconName::ArrowUpRight)}</TraceIcon>
            </TraceLine>
        </Trace>
    }
}
