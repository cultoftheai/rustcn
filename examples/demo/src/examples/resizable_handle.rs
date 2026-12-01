use gpui::{App, FontWeight, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn resizable_handle(cx: &App) -> impl IntoElement {
    markup! {
        <ResizablePanelGroup
            orientation={ResizableOrientation::Horizontal}
            min_h={px(200.)}
            max_w={px(384.)}
            rounded={cx.theme().radius_lg}
            border_1
            border_color={cx.theme().border}
        >
            <ResizablePanel default_size={25.}>
                <div flex h_full items_center justify_center p_6>
                    <div font_weight={FontWeight::SEMIBOLD}>"Sidebar"</div>
                </div>
            </ResizablePanel>
            <ResizableHandle with_handle=true />
            <ResizablePanel default_size={75.}>
                <div flex h_full items_center justify_center p_6>
                    <div font_weight={FontWeight::SEMIBOLD}>"Content"</div>
                </div>
            </ResizablePanel>
        </ResizablePanelGroup>
    }
}
