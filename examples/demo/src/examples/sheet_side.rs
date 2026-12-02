use gpui::{Context, IntoElement, Render, Window, div, prelude::*, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const SIDES: [(SheetSide, &str); 4] = [
    (SheetSide::Top, "Top"),
    (SheetSide::Right, "Right"),
    (SheetSide::Bottom, "Bottom"),
    (SheetSide::Left, "Left"),
];

const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.";

pub struct SheetSides {
    open: bool,
    side: SheetSide,
}

impl SheetSides {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            open: false,
            side: SheetSide::Right,
        }
    }
}

impl Render for SheetSides {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let max_height = match self.side {
            SheetSide::Top | SheetSide::Bottom => window.viewport_size().height * 0.5,
            SheetSide::Right | SheetSide::Left => window.viewport_size().height,
        };
        markup! {
            <div flex flex_wrap gap_2>
                for (ix, (side, label)) in SIDES.into_iter().enumerate() {
                    <Button
                        id={("side", ix)}
                        variant={ButtonVariant::Outline}
                        on:click={cx.listener(move |this, _, _, cx| {
                            this.side = side;
                            this.open = true;
                            cx.notify();
                        })}
                    >
                        {label}
                    </Button>
                }
                <Sheet
                    open={self.open}
                    side={self.side}
                    max_h={max_height}
                    title="Edit profile"
                    description="Make changes to your profile here. Click save when you're done."
                    footer=<SheetFooter>
                        <Button>"Save changes"</Button>
                        <Button
                            variant={ButtonVariant::Outline}
                            on:click={cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            })}
                        >
                            "Cancel"
                        </Button>
                    </SheetFooter>
                    on_close={move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    }}
                >
                    <div id="content" min_h_0 px_4 overflow_y_scroll>
                        for _ in 0..10 {
                            <div mb_2 line_height={relative(1.625)}>{LOREM}</div>
                        }
                    </div>
                </Sheet>
            </div>
        }
    }
}
