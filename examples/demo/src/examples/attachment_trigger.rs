use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct AttachmentTrigger {
    open: bool,
}

impl AttachmentTrigger {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for AttachmentTrigger {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <div w_full max_w={px(384.)} py_12>
                <Attachment
                    w_full
                    media={AttachmentMedia::Icon(IconName::FileSearch)}
                    title="research-summary.pdf"
                    description="Open preview dialog"
                    on_click={cx.listener(|this, _, _, cx| {
                        this.open = true;
                        cx.notify();
                    })}
                >
                    <AttachmentAction icon={IconName::Copy} />
                    <AttachmentAction icon={IconName::X} />
                </Attachment>
                <Dialog
                    w={px(448.)}
                    open={self.open}
                    title="research-summary.pdf"
                    description="The attachment trigger fills the card and opens the dialog, while the actions stay independently clickable above it."
                    on_close={move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    }}
                />
            </div>
        }
    }
}
