use gpui::{IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn empty_avatar() -> impl IntoElement {
    markup! {
        <Empty>
            <EmptyHeader>
                <EmptyMedia>
                    <Avatar
                        w={px(48.)}
                        h={px(48.)}
                        image="images/shadcn.jpg"
                        fallback="LR"
                        grayscale=true
                    />
                </EmptyMedia>
                <EmptyTitle>"User Offline"</EmptyTitle>
                <EmptyDescription>
                    "This user is currently offline. You can leave a message to notify them or try again later."
                </EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button size={ButtonSize::Small}>"Leave Message"</Button>
            </EmptyContent>
        </Empty>
    }
}
