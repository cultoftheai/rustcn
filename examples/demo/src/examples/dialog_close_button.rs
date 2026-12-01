use gpui::{Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DialogCloseButton {
    open: bool,
    link: Entity<InputState>,
}

impl DialogCloseButton {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let link = cx.new(|cx| {
            let mut state = InputState::new(cx);
            state.set_text("https://ui.shadcn.com/docs/installation", cx);
            state
        });
        Self { open: false, link }
    }
}

impl Render for DialogCloseButton {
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
                    "Share"
                </Button>
                <Dialog
                    w={px(448.)}
                    open={self.open}
                    title="Share link"
                    description="Anyone who has this link will be able to view this."
                    footer=<DialogFooter justify_start>
                        <Button on:click={cx.listener(|this, _, _, cx| {
                            this.open = false;
                            cx.notify();
                        })}>
                            "Close"
                        </Button>
                    </DialogFooter>
                    on_close={move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    }}
                >
                    <div flex items_center gap_2>
                        <div flex flex_1 flex_col gap_2>
                            <Input state={&self.link} />
                        </div>
                    </div>
                </Dialog>
            </div>
        }
    }
}
