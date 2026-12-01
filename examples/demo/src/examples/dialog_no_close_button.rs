use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DialogNoCloseButton {
    open: bool,
}

impl DialogNoCloseButton {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for DialogNoCloseButton {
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
                    "No Close Button"
                </Button>
                <Dialog
                    open={self.open}
                    show_close_button={false}
                    title="No Close Button"
                    description="This dialog doesn't have a close button in the top-right corner."
                    on_close={move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    }}
                />
            </div>
        }
    }
}
