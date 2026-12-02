use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn trace_group() -> impl IntoElement {
    markup! {
        <Trace max_w={px(384.)}>
            <TraceLine>
                <TraceIcon>{Icon::new(IconName::Search)}</TraceIcon>
                <TraceTitle>"Searched for minimumReleaseAge"</TraceTitle>
            </TraceLine>
            <TraceLine>
                <TraceIcon>{Icon::new(IconName::FileText)}</TraceIcon>
                <TraceTitle>"Read pnpm-workspace.yaml"</TraceTitle>
            </TraceLine>
            <TraceLine>
                <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                <TraceTitle>"Ran pnpm install"</TraceTitle>
            </TraceLine>
        </Trace>
    }
}
