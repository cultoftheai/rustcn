use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn attachment_states() -> impl IntoElement {
    markup! {
        <div flex flex_col gap_2 w_full max_w={px(384.)}>
            <Attachment
                state={AttachmentState::Idle}
                w_full
                media={AttachmentMedia::Icon(IconName::Clock)}
                title="selected-file.pdf"
                description="Ready to upload"
            >
                <AttachmentAction icon={IconName::X} />
            </Attachment>
            <Attachment
                state={AttachmentState::Uploading}
                w_full
                media={AttachmentMedia::Spinner}
                title={Shimmer::new("design-system.zip")}
                description="Uploading · 64%"
            >
                <AttachmentAction icon={IconName::X} />
            </Attachment>
            <Attachment
                state={AttachmentState::Processing}
                w_full
                media={AttachmentMedia::Icon(IconName::FileText)}
                title={Shimmer::new("market-research.pdf")}
                description="Processing document"
            >
                <AttachmentAction icon={IconName::X} />
            </Attachment>
            <Attachment
                state={AttachmentState::Error}
                w_full
                media={AttachmentMedia::Icon(IconName::FileExclamationPoint)}
                title="financial-model.xlsx"
                description="Upload failed. Try again."
            >
                <AttachmentAction icon={IconName::RefreshCw} />
                <AttachmentAction icon={IconName::X} />
            </Attachment>
            <Attachment
                state={AttachmentState::Done}
                w_full
                media={AttachmentMedia::Icon(IconName::Check)}
                title="uploaded-report.pdf"
                description="Uploaded · 1.8 MB"
            >
                <AttachmentAction icon={IconName::X} />
            </Attachment>
        </div>
    }
}
