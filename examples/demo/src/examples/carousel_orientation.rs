use gpui::{Context, FontWeight, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct CarouselOrientationDemo {
    index: usize,
}

impl CarouselOrientationDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { index: 0 }
    }
}

impl Render for CarouselOrientationDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <Carousel
                w_full
                max_w={px(320.)}
                my_12
                orientation={CarouselOrientation::Vertical}
                align={CarouselAlign::Start}
                index={self.index}
                on_change={move |index, _, cx| entity.update(cx, |this, cx| {
                    this.index = index;
                    cx.notify();
                })}
            >
                <CarouselContent h={px(270.)} spacing={px(4.)}>
                    for number in 1..=5 {
                        <CarouselItem basis={0.5}>
                            <div p_1>
                                <Card>
                                    <CardContent flex items_center justify_center p_6>
                                        <div text_3xl line_height={px(36.)} font_weight={FontWeight::SEMIBOLD}>{number.to_string()}</div>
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
