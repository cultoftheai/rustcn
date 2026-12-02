use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn trace_status() -> impl IntoElement {
    markup! {
        <Trace max_w={px(384.)}>
            <TraceLine>
                <TraceIcon>{Icon::new(IconName::CircleCheck)}</TraceIcon>
                <TraceTitle>"Ran pnpm install"</TraceTitle>
            </TraceLine>
            <TraceLine status={TraceStatus::Error}>
                <TraceIcon>{Icon::new(IconName::CircleAlert)}</TraceIcon>
                <TraceTitle>"Failed to run pnpm lint"</TraceTitle>
            </TraceLine>
            <TraceLine status={TraceStatus::Running}>
                <TraceIcon><Spinner /></TraceIcon>
                <TraceTitle>"Running pnpm build"</TraceTitle>
            </TraceLine>
            <TraceLine status={TraceStatus::Pending}>
                <TraceIcon>{Icon::new(IconName::Circle)}</TraceIcon>
                <TraceTitle>"Run pnpm test"</TraceTitle>
            </TraceLine>
        </Trace>
    }
}
