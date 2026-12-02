use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn trace_static() -> impl IntoElement {
    markup! {
        <Trace max_w={px(384.)}>
            <TraceLine>
                <TraceIcon>{Icon::new(IconName::GitBranch)}</TraceIcon>
                <TraceTitle>"Created branch fix/frozen-lockfile"</TraceTitle>
            </TraceLine>
        </Trace>
    }
}
