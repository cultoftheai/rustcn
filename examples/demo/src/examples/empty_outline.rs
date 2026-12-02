use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn empty_outline() -> impl IntoElement {
    markup! {
        <Empty border_1>
            <EmptyHeader>
                <EmptyMedia variant={EmptyMediaVariant::Icon}>
                    {Icon::new(IconName::Cloud)}
                </EmptyMedia>
                <EmptyTitle>"Cloud Storage Empty"</EmptyTitle>
                <EmptyDescription>
                    "Upload files to your cloud storage to access them anywhere."
                </EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::Small}>
                    "Upload Files"
                </Button>
            </EmptyContent>
        </Empty>
    }
}
