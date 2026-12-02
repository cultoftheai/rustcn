use gpui::{Context, FontWeight, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const COUNT: usize = 5;

pub struct CarouselApi {
    index: usize,
}

impl CarouselApi {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { index: 0 }
    }
}

impl Render for CarouselApi {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        markup! {
            <div w_full max_w={px(320.)}>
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
                        for number in 1..=COUNT {
                            <CarouselItem>
                                <Card m_px>
                                    <CardContent flex items_center justify_center p_6 h={px(318.)}>
                                        <div text_size={px(36.)} line_height={px(40.)} font_weight={FontWeight::SEMIBOLD}>{number.to_string()}</div>
                                    </CardContent>
                                </Card>
                            </CarouselItem>
                        }
                    </CarouselContent>
                    <CarouselPrevious />
                    <CarouselNext />
                </Carousel>
                <div py_2 text_center text_sm text_color={cx.theme().muted_foreground}>
                    {format!("Slide {} of {}", self.index + 1, COUNT)}
                </div>
            </div>
        }
    }
}
