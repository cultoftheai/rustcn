use gpui::{Context, IntoElement, Render, Window, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct PopoverBasic {
    open: bool,
}

impl PopoverBasic {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for PopoverBasic {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <Popover
                open={self.open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                })}
                trigger=<Button variant={ButtonVariant::Outline} expanded={self.open}>"Open Popover"</Button>
            >
                <PopoverContent align={PopoverAlign::Start}>
                    <PopoverHeader>
                        <PopoverTitle>"Dimensions"</PopoverTitle>
                        <PopoverDescription>"Set the dimensions for the layer."</PopoverDescription>
                    </PopoverHeader>
                </PopoverContent>
            </Popover>
        }
    }
}
