use gpui::{IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn message_attachment() -> impl IntoElement {
    markup! {
        <div flex flex_col w_full max_w={px(384.)} gap_8 py_12>
            <Message align={MessageAlign::End}>
                <Attachment
                    orientation={AttachmentOrientation::Vertical}
                    media={AttachmentMedia::Image("images/photo-1497366754035.jpg".into())}
                />
                <Bubble align={BubbleAlign::End}>
                    <BubbleContent>
                        "Here's the image. Can you add it to the PDF? Use it for the cover page."
                    </BubbleContent>
                </Bubble>
            </Message>
            <Message>
                <Bubble variant={BubbleVariant::Muted}>
                    <BubbleContent>
                        "Done. Here's the PDF with the image added as the cover page."
                    </BubbleContent>
                </Bubble>
                <div flex>
                    <Attachment
                        media={AttachmentMedia::Icon(IconName::FileText)}
                        title="sales-dashboard.pdf"
                        description="PDF · 2.4 MB"
                    >
                        <AttachmentAction
                            icon={IconName::Download}
                            variant={ButtonVariant::Secondary}
                            size={ButtonSize::IconSmall}
                        />
                    </Attachment>
                </div>
            </Message>
            <Message align={MessageAlign::End}>
                <Bubble align={BubbleAlign::End}>
                    <BubbleContent>"Thanks. Looks good."</BubbleContent>
                </Bubble>
            </Message>
        </div>
    }
}
