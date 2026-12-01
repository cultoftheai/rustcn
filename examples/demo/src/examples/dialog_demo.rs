use gpui::{Context, Entity, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DialogDemo {
    open: bool,
    name: Entity<InputState>,
    username: Entity<InputState>,
}

impl DialogDemo {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            name: input(cx, "Pedro Duarte"),
            username: input(cx, "@peduarte"),
        }
    }
}

fn input(cx: &mut Context<DialogDemo>, text: &'static str) -> Entity<InputState> {
    cx.new(|cx| {
        let mut state = InputState::new(cx);
        state.set_text(text, cx);
        state
    })
}

impl Render for DialogDemo {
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
                    "Open Dialog"
                </Button>
                <Dialog
                    open={self.open}
                    title="Edit profile"
                    description="Make changes to your profile here. Click save when you're done."
                    footer=<DialogFooter>
                        <Button
                            variant={ButtonVariant::Outline}
                            on:click={cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            })}
                        >
                            "Cancel"
                        </Button>
                        <Button>"Save changes"</Button>
                    </DialogFooter>
                    on_close={move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    }}
                >
                    <div flex flex_col w_full gap_5>
                        <div flex flex_col w_full gap_2>
                            <Label>"Name"</Label>
                            <Input state={&self.name} />
                        </div>
                        <div flex flex_col w_full gap_2>
                            <Label>"Username"</Label>
                            <Input state={&self.username} />
                        </div>
                    </div>
                </Dialog>
            </div>
        }
    }
}
