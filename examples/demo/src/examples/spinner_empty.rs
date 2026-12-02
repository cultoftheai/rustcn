use gpui::{IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn spinner_empty() -> impl IntoElement {
    markup! {
        <Empty w_full>
            <EmptyHeader>
                <EmptyMedia variant={EmptyMediaVariant::Icon}>
                    <Spinner />
                </EmptyMedia>
                <EmptyTitle>"Processing your request"</EmptyTitle>
                <EmptyDescription>
                    "Please wait while we process your request. Do not refresh the page."
                </EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button variant={ButtonVariant::Outline} size={ButtonSize::Small}>"Cancel"</Button>
            </EmptyContent>
        </Empty>
    }
}
