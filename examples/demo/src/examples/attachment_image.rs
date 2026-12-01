use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const IMAGES: [(&str, &str, &str, &str); 3] = [
    (
        "workspace.png",
        "PNG · 820 KB",
        "images/photo-1497366754035.jpg",
        "https://images.unsplash.com/photo-1497366754035-f200968a6e72?w=900&auto=format&fit=crop&q=80",
    ),
    (
        "desk-reference.jpg",
        "JPG · 1.1 MB",
        "images/photo-1497215728101.jpg",
        "https://images.unsplash.com/photo-1497215728101-856f4ea42174?w=900&auto=format&fit=crop&q=80",
    ),
    (
        "office-reference.jpg",
        "JPG · 940 KB",
        "images/photo-1497366811353.jpg",
        "https://images.unsplash.com/photo-1497366811353-6870744d04b2?w=900&auto=format&fit=crop&q=80",
    ),
];

pub fn attachment_image() -> impl IntoElement {
    markup! {
        <AttachmentGroup w_full max_w={px(384.)}>
            for (ix, (name, meta, src, url)) in IMAGES.into_iter().enumerate() {
                <Attachment
                    id={("attachment_image", ix)}
                    orientation={AttachmentOrientation::Vertical}
                    media={AttachmentMedia::Image(src.into())}
                    title={name}
                    description={meta}
                    on_click={move |_, _, cx| cx.open_url(url)}
                >
                    <AttachmentAction id={("remove", ix)} icon={IconName::X} />
                </Attachment>
            }
        </AttachmentGroup>
    }
}
