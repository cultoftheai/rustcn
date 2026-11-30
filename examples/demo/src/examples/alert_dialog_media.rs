use gpui::{Context, IntoElement, Render, Window, div, prelude::*, svg};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct AlertDialogWithMedia {
    open: bool,
}

impl AlertDialogWithMedia {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for AlertDialogWithMedia {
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
                    "Share Project"
                </Button>
                <AlertDialog
                    open={self.open}
                    media=<AlertDialogMedia>
                        {svg().path("icons/circle-fading-plus.svg").size_6().text_color(theme.popover_foreground)}
                    </AlertDialogMedia>
                    title="Share this project?"
                    description="Anyone with the link will be able to view and edit this project."
                    cancel="Cancel"
                    action=<Button>"Share"</Button>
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
