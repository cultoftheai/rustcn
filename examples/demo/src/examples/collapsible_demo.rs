use gpui::{Context, FontWeight, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CollapsibleDemo {
    open: bool,
}

impl CollapsibleDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for CollapsibleDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let theme = cx.theme();
        markup! {
            <Collapsible flex flex_col gap_2 w={px(350.)}>
                <div flex items_center justify_between gap_4 px_4>
                    <div
                        text_size={theme.text_sm}
                        line_height={px(20.)}
                        font_weight={FontWeight::SEMIBOLD}
                    >
                        "Order #4189"
                    </div>
                    <CollapsibleTrigger
                        open={self.open}
                        on_open_change={move |open, _, cx| entity.update(cx, |this, cx| {
                            this.open = open;
                            cx.notify();
                        })}
                    >
                        <Button
                            variant={ButtonVariant::Ghost}
                            size={ButtonSize::Icon}
                            expanded={self.open}
                        >
                            {Icon::new(IconName::ChevronsUpDown)}
                        </Button>
                    </CollapsibleTrigger>
                </div>
                <div
                    flex
                    items_center
                    justify_between
                    rounded={theme.radius_md}
                    border_1
                    border_color={theme.border}
                    px_4
                    py_2
                    text_size={theme.text_sm}
                    line_height={px(20.)}
                >
                    <div text_color={theme.muted_foreground}>"Status"</div>
                    <div font_weight={FontWeight::MEDIUM}>"Shipped"</div>
                </div>
                <CollapsibleContent open={self.open} flex flex_col gap_2>
                    <div
                        rounded={theme.radius_md}
                        border_1
                        border_color={theme.border}
                        px_4
                        py_2
                        text_size={theme.text_sm}
                        line_height={px(20.)}
                    >
                        <div font_weight={FontWeight::MEDIUM}>"Shipping address"</div>
                        <div text_color={theme.muted_foreground}>"100 Market St, San Francisco"</div>
                    </div>
                    <div
                        rounded={theme.radius_md}
                        border_1
                        border_color={theme.border}
                        px_4
                        py_2
                        text_size={theme.text_sm}
                        line_height={px(20.)}
                    >
                        <div font_weight={FontWeight::MEDIUM}>"Items"</div>
                        <div text_color={theme.muted_foreground}>"2x Studio Headphones"</div>
                    </div>
                </CollapsibleContent>
            </Collapsible>
        }
    }
}
