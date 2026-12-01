use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn attachment_sizes() -> impl IntoElement {
    markup! {
        <div flex flex_col gap_3 w_full max_w={px(384.)}>
            <Attachment
                size={AttachmentSize::Default}
                w_full
                media={AttachmentMedia::Icon(IconName::FileText)}
                title="Default attachment"
                description="PDF · 2.4 MB"
            />
            <Attachment
                size={AttachmentSize::Small}
                w_full
                media={AttachmentMedia::Icon(IconName::FileText)}
                title="Small attachment"
                description="PDF · 2.4 MB"
            />
            <Attachment
                size={AttachmentSize::ExtraSmall}
                w_full
                media={AttachmentMedia::Icon(IconName::FileText)}
                title="Extra small attachment"
            />
        </div>
    }
}
