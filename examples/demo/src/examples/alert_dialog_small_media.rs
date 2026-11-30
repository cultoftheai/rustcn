use gpui::{Context, IntoElement, Render, Window, div, prelude::*, svg};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct AlertDialogSmallWithMedia {
    open: bool,
}

impl AlertDialogSmallWithMedia {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for AlertDialogSmallWithMedia {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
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
                    "Show Dialog"
                </Button>
                <AlertDialog
                    open={self.open}
                    size={AlertDialogSize::Small}
                    media=<AlertDialogMedia>
                        {svg().path("icons/bluetooth.svg").size_6().text_color(theme.popover_foreground)}
                    </AlertDialogMedia>
                    title="Allow accessory to connect?"
                    description="Do you want to allow the USB accessory to connect to this device?"
                    cancel="Don't allow"
                    action=<Button>"Allow"</Button>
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
