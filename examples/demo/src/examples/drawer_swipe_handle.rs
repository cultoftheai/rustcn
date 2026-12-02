use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DrawerSwipeHandleDemo {
    open: bool,
}

impl DrawerSwipeHandleDemo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for DrawerSwipeHandleDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let theme = cx.theme();
        markup! {
            <div>
                <Button
                    variant={ButtonVariant::Secondary}
                    on:click={cx.listener(|this, _, _, cx| {
                        this.open = true;
                        cx.notify();
                    })}
                >
                    "Open Drawer"
                </Button>
                <Drawer
                    open={self.open}
                    show_swipe_handle={true}
                    title="Drawer"
                    description="Drawer with a swipe handle."
                    footer=<DrawerFooter>
                        <Button on:click={cx.listener(|this, _, _, cx| {
                            this.open = false;
                            cx.notify();
                        })}>
                            "Close"
                        </Button>
                    </DrawerFooter>
                    on_close={move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        })
                    }}
                >
                    <div flex_1 p_4>
                        <div w_full h_80 rounded={theme.radius_2xl} bg={theme.muted} />
                    </div>
                </Drawer>
            </div>
        }
    }
}
