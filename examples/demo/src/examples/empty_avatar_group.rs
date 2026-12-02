use gpui::{App, BoxShadow, IntoElement, div, point, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn empty_avatar_group(cx: &App) -> impl IntoElement {
    let ring = vec![BoxShadow {
        color: cx.theme().background,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(2.),
    }];
    markup! {
        <Empty>
            <EmptyHeader>
                <EmptyMedia>
                    <div flex w={px(128.)}>
                        <Avatar
                            w={px(48.)}
                            h={px(48.)}
                            mr={px(-8.)}
                            grayscale=true
                            shadow={ring.clone()}
                            image="images/shadcn.jpg"
                            fallback="CN"
                        />
                        <Avatar
                            w={px(48.)}
                            h={px(48.)}
                            mr={px(-8.)}
                            grayscale=true
                            shadow={ring.clone()}
                            image="images/maxleiter.png"
                            fallback="LR"
                        />
                        <Avatar
                            w={px(48.)}
                            h={px(48.)}
                            grayscale=true
                            shadow={ring}
                            image="images/evilrabbit.png"
                            fallback="ER"
                        />
                    </div>
                </EmptyMedia>
                <EmptyTitle>"No Team Members"</EmptyTitle>
                <EmptyDescription>
                    "Invite your team to collaborate on this project."
                </EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button size={ButtonSize::Small} icon_start={IconName::Plus}>
                    "Invite Members"
                </Button>
            </EmptyContent>
        </Empty>
    }
}
