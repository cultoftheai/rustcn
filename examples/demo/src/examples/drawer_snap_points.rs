use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct DrawerSnapPoints {
    open: bool,
}

impl DrawerSnapPoints {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for DrawerSnapPoints {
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
                    "Open Snap Drawer"
                </Button>
                <Drawer
                    open={self.open}
                    snap_points={[DrawerSnapPoint::Height(px(496.)), DrawerSnapPoint::Fraction(1.)]}
                    show_swipe_handle={true}
                    title="Snap points"
                    description="Drag the drawer to snap between a compact peek and a near full-height view."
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
