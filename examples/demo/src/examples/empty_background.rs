use gpui::{App, IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn empty_background(cx: &App) -> impl IntoElement {
    markup! {
        <Empty h_full bg={cx.theme().muted.opacity(0.3)}>
            <EmptyHeader>
                <EmptyMedia variant={EmptyMediaVariant::Icon}>
                    {Icon::new(IconName::Bell)}
                </EmptyMedia>
                <EmptyTitle>"No Notifications"</EmptyTitle>
                <EmptyDescription w={px(320.)}>
                    "You're all caught up. New notifications will appear here."
                </EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button variant={ButtonVariant::Outline} icon_start={IconName::RefreshCcw}>
                    "Refresh"
                </Button>
            </EmptyContent>
        </Empty>
    }
}
