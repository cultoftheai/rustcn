use gpui::{App, IntoElement, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn empty_demo(cx: &App) -> impl IntoElement {
    markup! {
        <Empty>
            <EmptyHeader>
                <EmptyMedia variant={EmptyMediaVariant::Icon}>
                    {Icon::new(IconName::FolderCode)}
                </EmptyMedia>
                <EmptyTitle>"No Projects Yet"</EmptyTitle>
                <EmptyDescription>
                    "You haven't created any projects yet. Get started by creating your first project."
                </EmptyDescription>
            </EmptyHeader>
            <EmptyContent flex_row justify_center gap_2>
                <Button>"Create Project"</Button>
                <Button variant={ButtonVariant::Outline}>"Import Project"</Button>
            </EmptyContent>
            <Button
                variant={ButtonVariant::Link}
                size={ButtonSize::Small}
                text_color={cx.theme().muted_foreground}
                icon_end={IconName::ArrowUpRight}
            >
                "Learn More"
            </Button>
        </Empty>
    }
}
