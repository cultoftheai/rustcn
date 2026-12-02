use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct BubblePopover {
    open: bool,
}

impl BubblePopover {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { open: false }
    }
}

impl Render for BubblePopover {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let icon_color = if self.open {
            cx.theme().destructive
        } else {
            cx.theme().foreground
        };
        markup! {
            <div flex flex_col w_full max_w={px(384.)} gap_4 py_12>
                <Bubble align={BubbleAlign::End}>
                    <BubbleContent>"Run the build script."</BubbleContent>
                </Bubble>
                <Bubble variant={BubbleVariant::Destructive}>
                    <BubbleContent>"Failed to run the command."</BubbleContent>
                    <BubbleReactions p_0>
                        <Popover
                            open={self.open}
                            on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                                this.open = open;
                                cx.notify();
                            })}
                            trigger=<Button
                                variant={ButtonVariant::Ghost}
                                size={ButtonSize::IconExtraSmall}
                                expanded={self.open}
                                text_color={icon_color}
                            >
                                {Icon::new(IconName::Info)}
                            </Button>
                        >
                            <PopoverContent>
                                <PopoverHeader>
                                    <PopoverTitle>"Command failed with exit code 1"</PopoverTitle>
                                    <PopoverDescription>
                                        "ENOENT: no such file or directory, open pnpm-lock.yaml"
                                    </PopoverDescription>
                                </PopoverHeader>
                            </PopoverContent>
                        </Popover>
                    </BubbleReactions>
                </Bubble>
            </div>
        }
    }
}
