use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const IMAGES: [(&str, &str, &str); 3] = [
    (
        "workspace.png",
        "PNG · 820 KB",
        "images/photo-1497366754035.jpg",
    ),
    (
        "desk-reference.jpg",
        "JPG · 1.1 MB",
        "images/photo-1497215728101.jpg",
    ),
    (
        "office-reference.jpg",
        "JPG · 940 KB",
        "images/photo-1497366811353.jpg",
    ),
];

pub fn attachment_demo() -> impl IntoElement {
    markup! {
        <div flex flex_col gap_3 w_full max_w={px(384.)}>
            <AttachmentGroup>
                for (ix, (name, meta, src)) in IMAGES.into_iter().enumerate() {
                    <Attachment
                        id={("attachment_demo", ix)}
                        orientation={AttachmentOrientation::Vertical}
                        media={AttachmentMedia::Image(src.into())}
                        title={name}
                        description={meta}
                    />
                }
            </AttachmentGroup>
            <Attachment
                state={AttachmentState::Uploading}
                w_full
                media={AttachmentMedia::Icon(IconName::LoaderCircle)}
                title="sales-dashboard.pdf"
                description="Uploading · 64%"
            >
                <AttachmentAction icon={IconName::X} />
            </Attachment>
            <Attachment
                w_full
                media={AttachmentMedia::Icon(IconName::FileCode)}
                title="message-renderer.tsx"
                description="TypeScript · 12 KB"
            >
                <AttachmentAction icon={IconName::X} />
            </Attachment>
        </div>
    }
}
