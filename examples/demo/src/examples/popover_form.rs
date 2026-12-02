use gpui::{Context, Entity, IntoElement, Render, Window, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct PopoverForm {
    open: bool,
    width: Entity<InputState>,
    height: Entity<InputState>,
}

impl PopoverForm {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            width: input(cx, "100%"),
            height: input(cx, "25px"),
        }
    }
}

fn input(cx: &mut Context<PopoverForm>, text: &'static str) -> Entity<InputState> {
    cx.new(|cx| {
        let mut state = InputState::new(cx);
        state.set_text(text, cx);
        state
    })
}

impl Render for PopoverForm {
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
                <PopoverContent w={px(256.)} align={PopoverAlign::Start}>
                    <PopoverHeader>
                        <PopoverTitle>"Dimensions"</PopoverTitle>
                        <PopoverDescription>"Set the dimensions for the layer."</PopoverDescription>
                    </PopoverHeader>
                    <div flex flex_col w_full gap_4>
                        <div flex flex_row items_center w_full gap_2>
                            <Label w={px(73.)} flex_none line_height={relative(1.375)}>"Width"</Label>
                            <Input state={&self.width} flex_1 />
                        </div>
                        <div flex flex_row items_center w_full gap_2>
                            <Label w={px(73.)} flex_none line_height={relative(1.375)}>"Height"</Label>
                            <Input state={&self.height} flex_1 />
                        </div>
                    </div>
                </PopoverContent>
            </Popover>
        }
    }
}
