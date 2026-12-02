use gpui::{Context, Entity, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct SheetDemo {
    open: bool,
    name: Entity<InputState>,
    username: Entity<InputState>,
}

impl SheetDemo {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            name: input(cx, "Pedro Duarte"),
            username: input(cx, "@peduarte"),
        }
    }
}

fn input(cx: &mut Context<SheetDemo>, text: &'static str) -> Entity<InputState> {
    cx.new(|cx| {
        let mut state = InputState::new(cx);
        state.set_text(text, cx);
        state
    })
}

impl Render for SheetDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        markup! {
            <div>
                <Button
                    variant={ButtonVariant::Outline}
                    on:click={cx.listener(|this, _, _, cx| {
                        this.open = true;
                        cx.notify();
                    })}
                >
                    "Open"
                </Button>
                <Sheet
                    open={self.open}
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
                            "Close"
                        </Button>
                    </SheetFooter>
                    on_close={move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    }}
                >
                    <div flex flex_col flex_1 gap_6 px_4>
                        <div flex flex_col gap_3>
                            <Label>"Name"</Label>
                            <Input state={&self.name} />
                        </div>
                        <div flex flex_col gap_3>
                            <Label>"Username"</Label>
                            <Input state={&self.username} />
                        </div>
                    </div>
                </Sheet>
            </div>
        }
    }
}
