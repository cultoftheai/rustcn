use gpui::{App, FontWeight, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn resizable_demo(cx: &App) -> impl IntoElement {
    markup! {
        <ResizablePanelGroup
            orientation={ResizableOrientation::Horizontal}
            max_w={px(384.)}
            rounded={cx.theme().radius_lg}
            border_1
            border_color={cx.theme().border}
        >
            <ResizablePanel default_size={50.}>
                <div flex h={px(200.)} items_center justify_center p_6>
                    <div font_weight={FontWeight::SEMIBOLD}>"One"</div>
                </div>
            </ResizablePanel>
            <ResizableHandle with_handle=true />
            <ResizablePanel default_size={50.}>
                <ResizablePanelGroup orientation={ResizableOrientation::Vertical}>
                    <ResizablePanel default_size={25.}>
                        <div flex h_full items_center justify_center p_6>
                            <div font_weight={FontWeight::SEMIBOLD}>"Two"</div>
                        </div>
                    </ResizablePanel>
                    <ResizableHandle with_handle=true />
                    <ResizablePanel default_size={75.}>
                        <div flex h_full items_center justify_center p_6>
                            <div font_weight={FontWeight::SEMIBOLD}>"Three"</div>
                        </div>
                    </ResizablePanel>
                </ResizablePanelGroup>
            </ResizablePanel>
        </ResizablePanelGroup>
    }
}
