use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DrawerNonModal {
    open: bool,
}

impl DrawerNonModal {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for DrawerNonModal {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let theme = cx.theme();
        markup! {
            <div>
                <Button
                    variant={ButtonVariant::Outline}
                    on:click={cx.listener(|this, _, _, cx| {
                        this.open = true;
                        cx.notify();
                    })}
                >
                    "Non Modal"
                </Button>
                <Drawer
                    open={self.open}
                    modal={false}
                    disable_pointer_dismissal={true}
                    swipe_direction={DrawerSwipeDirection::Right}
                    title="Non Modal Drawer"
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
                    <div flex flex_col flex_1 p_4>
                        <div flex_1 rounded={theme.radius_2xl} bg={theme.muted} />
                    </div>
                </Drawer>
            </div>
        }
    }
}
