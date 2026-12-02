use gpui::{App, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const DRAWERS: [(&str, &str, Option<&str>); 4] = [
    (
        "Drawer",
        "Open another drawer from the same direction.",
        Some("Open Nested Drawer"),
    ),
    (
        "Nested Drawer",
        "The parent drawer stays mounted behind this one.",
        Some("Open Third Drawer"),
    ),
    (
        "Third Drawer",
        "Two drawers are stacked behind this one.",
        Some("Open Fourth Drawer"),
    ),
    (
        "Fourth Drawer",
        "This is the frontmost drawer in the stack.",
        None,
    ),
];

pub struct DrawerNested {
    open: [bool; 4],
}

impl DrawerNested {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: [false; 4] }
    }
}

fn set_open(
    view: &Entity<DrawerNested>,
    ix: usize,
    open: bool,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let view = view.clone();
    move |_, cx| {
        view.update(cx, |this, cx| {
            this.open[ix] = open;
            cx.notify();
        })
    }
}

impl Render for DrawerNested {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let viewport = window.viewport_size();
        let mobile = viewport.width < px(768.);
        let direction = if mobile {
            DrawerSwipeDirection::Down
        } else {
            DrawerSwipeDirection::Right
        };
        let theme = cx.theme();
        markup! {
            <div>
                <Button
                    variant={ButtonVariant::Secondary}
                    on:click={cx.listener(|this, _, _, cx| {
                        this.open[0] = true;
                        cx.notify();
                    })}
                >
                    "Open Drawer"
                </Button>
                for (ix, (title, description, next)) in DRAWERS.into_iter().enumerate() {
                    <Drawer
                        id={("nested", ix)}
                        open={self.open[ix]}
                        swipe_direction={direction}
                        show_swipe_handle={mobile}
                        title={title}
                        description={description}
                        footer=<DrawerFooter>
                            if let Some(next) = next {
                                <Button
                                    id={("nested-open", ix)}
                                    variant={ButtonVariant::Outline}
                                    on:click={cx.listener(move |this, _, _, cx| {
                                        this.open[ix + 1] = true;
                                        cx.notify();
                                    })}
                                >
                                    {next}
                                </Button>
                            }
                            <Button
                                id={("nested-close", ix)}
                                variant={ButtonVariant::Outline}
                                on:click={cx.listener(move |this, _, _, cx| {
                                    this.open[ix] = false;
                                    cx.notify();
                                })}
                            >
                                "Close"
                            </Button>
                        </DrawerFooter>
                        on_close={set_open(&view, ix, false)}
                    >
                        <div flex flex_col flex_1 p_4>
                            if mobile {
                                <div
                                    w_full
                                    h={(viewport.width - px(32.)) * (9. / 16.)}
                                    bg={theme.muted}
                                />
                            } else {
                                <div flex_1 bg={theme.muted} />
                            }
                        </div>
                    </Drawer>
                }
            </div>
        }
    }
}
