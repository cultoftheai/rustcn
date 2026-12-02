use std::time::Duration;

use gpui::{Context, FontWeight, IntoElement, Render, Task, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const COUNT: usize = 5;
const DELAY: Duration = Duration::from_millis(2000);

pub struct CarouselPlugin {
    index: usize,
    stopped: bool,
    autoplay: Option<Task<()>>,
}

impl CarouselPlugin {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            index: 0,
            stopped: false,
            autoplay: Some(autoplay(cx)),
        }
    }

    fn hover(&mut self, hovered: bool, cx: &mut Context<Self>) {
        self.autoplay = (!hovered && !self.stopped).then(|| autoplay(cx));
    }

    fn change(&mut self, index: usize, cx: &mut Context<Self>) {
        self.index = index;
        self.stopped = true;
        self.autoplay = None;
        cx.notify();
    }
}

fn autoplay(cx: &mut Context<CarouselPlugin>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(DELAY).await;
            let advanced = this.update(cx, |this, cx| {
                this.index = (this.index + 1) % COUNT;
                cx.notify();
            });
            if advanced.is_err() {
                break;
            }
        }
    })
}

impl Render for CarouselPlugin {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let hovered = cx.entity();
        let changed = cx.entity();
        markup! {
            <div
                id="carousel-plugin"
                w_full
                max_w={px(320.)}
                on_hover={move |hovered_now: &bool, _, cx| hovered.update(cx, |this, cx| this.hover(*hovered_now, cx))}
            >
                <Carousel
                    w_full
                    index={self.index}
                    on_change={move |index, _, cx| changed.update(cx, |this, cx| this.change(index, cx))}
                >
                    <CarouselContent>
                        for number in 1..=COUNT {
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
            </div>
        }
    }
}
