use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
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
                        {Icon::new(IconName::CircleFadingPlus).size_6()}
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
