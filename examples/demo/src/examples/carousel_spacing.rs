use gpui::{Context, FontWeight, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CarouselSpacing {
    index: usize,
}

impl CarouselSpacing {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { index: 0 }
    }
}

impl Render for CarouselSpacing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Carousel
                w_full
                max_w={px(384.)}
                index={self.index}
                on_change={move |index, _, cx| entity.update(cx, |this, cx| {
                    this.index = index;
                    cx.notify();
                })}
            >
                <CarouselContent spacing={px(4.)}>
                    for number in 1..=5 {
                        <CarouselItem basis={1. / 3.}>
                            <div p_1>
                                <Card>
                                    <CardContent flex items_center justify_center p_6 h={px(117.33)}>
                                        <div text_2xl line_height={px(32.)} font_weight={FontWeight::SEMIBOLD}>{number.to_string()}</div>
                                    </CardContent>
                                </Card>
                            </div>
                        </CarouselItem>
                    }
                </CarouselContent>
                <CarouselPrevious />
                <CarouselNext />
            </Carousel>
        }
    }
}
