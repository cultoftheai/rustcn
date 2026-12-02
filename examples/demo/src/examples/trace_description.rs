use gpui::{App, IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn trace_description(cx: &App) -> impl IntoElement {
    markup! {
        <Trace max_w={px(384.)}>
            <TraceLine>
                <TraceIcon>{Icon::new(IconName::FilePen)}</TraceIcon>
                <TraceTitle>"Edited components/settings/notification-preferences-form.tsx"</TraceTitle>
                <TraceDescription font_family={cx.theme().font_mono.clone()}>"+48 −12"</TraceDescription>
            </TraceLine>
            <TraceLine>
                <TraceIcon>{Icon::new(IconName::Terminal)}</TraceIcon>
                <TraceTitle>"Ran pnpm test"</TraceTitle>
                <TraceDescription>"14s"</TraceDescription>
            </TraceLine>
            <TraceLine>
                <TraceIcon>{Icon::new(IconName::Search)}</TraceIcon>
                <TraceTitle>"Searched for useChat"</TraceTitle>
                <TraceDescription>"8 results"</TraceDescription>
            </TraceLine>
        </Trace>
    }
}
