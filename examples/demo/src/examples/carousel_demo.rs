use gpui::{Context, FontWeight, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CarouselDemo {
    index: usize,
}

impl CarouselDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { index: 0 }
    }
}

impl Render for CarouselDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Carousel
                w_full
                max_w={px(320.)}
                index={self.index}
                on_change={move |index, _, cx| entity.update(cx, |this, cx| {
                    this.index = index;
                    cx.notify();
                })}
            >
                <CarouselContent>
                    for number in 1..=5 {
                        <CarouselItem>
                            <div p_1>
                                <Card>
                                    <CardContent flex items_center justify_center p_6 h={px(312.)}>
                                        <div text_size={px(36.)} line_height={px(40.)} font_weight={FontWeight::SEMIBOLD}>{number.to_string()}</div>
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
