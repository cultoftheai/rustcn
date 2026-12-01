use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

fn items() -> Vec<(&'static str, &'static str, AttachmentMedia)> {
    vec![
        (
            "briefing-notes.pdf",
            "PDF · 1.4 MB",
            AttachmentMedia::Icon(IconName::FileText),
        ),
        (
            "workspace.png",
            "PNG · 820 KB",
            AttachmentMedia::Image("images/photo-1497366754035.jpg".into()),
        ),
        (
            "customers.csv",
            "CSV · 18 KB",
            AttachmentMedia::Icon(IconName::Table),
        ),
        (
            "renderer.tsx",
            "TSX · 12 KB",
            AttachmentMedia::Icon(IconName::FileCode),
        ),
    ]
}

pub fn attachment_group() -> impl IntoElement {
    markup! {
        <AttachmentGroup w_full max_w={px(384.)}>
            for (ix, (name, meta, media)) in items().into_iter().enumerate() {
                <Attachment
                    id={("attachment_group", ix)}
                    w={px(256.)}
                    {media}
                    title={name}
                    description={meta}
                >
                    <AttachmentAction id={("remove", ix)} icon={IconName::X} />
                </Attachment>
            }
        </AttachmentGroup>
    }
}
