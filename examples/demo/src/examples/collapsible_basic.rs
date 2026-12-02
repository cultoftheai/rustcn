use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px, transparent_black};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CollapsibleBasic {
    open: bool,
}

impl CollapsibleBasic {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for CollapsibleBasic {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let theme = cx.theme();
        let (background, chevron) = if self.open {
            (theme.muted, IconName::ChevronUp)
        } else {
            (transparent_black(), IconName::ChevronDown)
        };
        markup! {
            <Card w={px(384.)}>
                <CardContent>
                    <Collapsible rounded={theme.radius_md} bg={background}>
                        <CollapsibleTrigger
                            w_full
                            open={self.open}
                            on_open_change={move |open, _, cx| entity.update(cx, |this, cx| {
                                this.open = open;
                                cx.notify();
                            })}
                        >
                            <Button variant={ButtonVariant::Ghost} w_full expanded={self.open}>
                                "Product details"
                                {Icon::new(chevron).ml_auto()}
                            </Button>
                        </CollapsibleTrigger>
                        <CollapsibleContent
                            open={self.open}
                            flex
                            flex_col
                            items_start
                            gap_2
                            p_2p5
                            pt_0
                            text_size={theme.text_sm}
                            line_height={px(20.)}
                        >
                            <div>
                                "This panel can be expanded or collapsed to reveal additional content."
                            </div>
                            <Button size={ButtonSize::ExtraSmall}>"Learn More"</Button>
                        </CollapsibleContent>
                    </Collapsible>
                </CardContent>
            </Card>
        }
    }
}
