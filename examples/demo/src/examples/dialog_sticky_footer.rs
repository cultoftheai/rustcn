use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.";

pub struct DialogStickyFooter {
    open: bool,
}

impl DialogStickyFooter {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for DialogStickyFooter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                    "Sticky Footer"
                </Button>
                <Dialog
                    open={self.open}
                    title="Sticky Footer"
                    description="This dialog has a sticky footer that stays visible while the content scrolls."
                    footer=<DialogFooter>
                        <Button
                            variant={ButtonVariant::Outline}
                            on:click={cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            })}
                        >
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
                    <div id="content" mx={px(-16.)} px_4 max_h={window.viewport_size().height * 0.5} overflow_y_scroll>
                        for _ in 0..10 {
                            <div mb_4 line_height={relative(1.5)}>{LOREM}</div>
                        }
                    </div>
                </Dialog>
            </div>
        }
    }
}
