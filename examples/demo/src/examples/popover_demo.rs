use gpui::{
    Context, Entity, FontWeight, IntoElement, Render, Window, div, prelude::*, px, relative,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct PopoverDemo {
    open: bool,
    width: Entity<InputState>,
    max_width: Entity<InputState>,
    height: Entity<InputState>,
    max_height: Entity<InputState>,
}

impl PopoverDemo {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            width: input(cx, "100%"),
            max_width: input(cx, "300px"),
            height: input(cx, "25px"),
            max_height: input(cx, "none"),
        }
    }
}

fn input(cx: &mut Context<PopoverDemo>, text: &'static str) -> Entity<InputState> {
    cx.new(|cx| {
        let mut state = InputState::new(cx);
        state.set_text(text, cx);
        state
    })
}

impl Render for PopoverDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <Popover
                open={self.open}
                on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                })}
                trigger=<Button variant={ButtonVariant::Outline} expanded={self.open}>"Open popover"</Button>
            >
                <PopoverContent w={px(320.)}>
                    <div flex flex_col gap_4>
                        <div flex flex_col gap_2>
                            <div line_height={relative(1.)} font_weight={FontWeight::MEDIUM}>"Dimensions"</div>
                            <div text_color={cx.theme().muted_foreground}>
                                "Set the dimensions for the layer."
                            </div>
                        </div>
                        <div flex flex_col gap_2>
                            <div grid grid_cols={3} items_center gap_4>
                                <Label>"Width"</Label>
                                <Input state={&self.width} col_span={2} />
                            </div>
                            <div grid grid_cols={3} items_center gap_4>
                                <Label>"Max. width"</Label>
                                <Input state={&self.max_width} col_span={2} />
                            </div>
                            <div grid grid_cols={3} items_center gap_4>
                                <Label>"Height"</Label>
                                <Input state={&self.height} col_span={2} />
                            </div>
                            <div grid grid_cols={3} items_center gap_4>
                                <Label>"Max. height"</Label>
                                <Input state={&self.max_height} col_span={2} />
                            </div>
                        </div>
                    </div>
                </PopoverContent>
            </Popover>
        }
    }
}
