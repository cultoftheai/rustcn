use std::time::Duration;

use gpui::{
    ClipboardItem, Context, FontWeight, IntoElement, Render, Window, div, prelude::*, px, rgb,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub struct InputGroupButtonExample {
    copied: bool,
    favorite: bool,
    info_open: bool,
}

impl InputGroupButtonExample {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            copied: false,
            favorite: false,
            info_open: false,
        }
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string("https://x.com/shadcn".into()));
        self.copied = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            this.update(cx, |this, cx| {
                this.copied = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Render for InputGroupButtonExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let theme = cx.theme();
        let star = Icon::new(IconName::Star).filled(self.favorite);
        let star = if self.favorite {
            star.text_color(rgb(0x155dfc))
        } else {
            star
        };
        markup! {
            <div flex flex_col gap_6 w_full max_w={px(384.)}>
                <InputGroup>
                    <InputGroupInput placeholder="https://x.com/shadcn" />
                    <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                        <InputGroupButton
                            size={InputGroupButtonSize::IconExtraSmall}
                            on_click={cx.listener(|this, _, _, cx| this.copy(cx))}
                        >
                            if self.copied {
                                {Icon::new(IconName::Check)}
                            } else {
                                {Icon::new(IconName::Copy)}
                            }
                        </InputGroupButton>
                    </InputGroupAddon>
                </InputGroup>
                <InputGroup rounded_full>
                    <InputGroupAddon>
                        <Popover
                            open={self.info_open}
                            on_open_change={move |open, _, cx| view.update(cx, |this, cx| {
                                this.info_open = open;
                                cx.notify();
                            })}
                            trigger=<InputGroupButton
                                variant={ButtonVariant::Secondary}
                                size={InputGroupButtonSize::IconExtraSmall}
                                expanded={self.info_open}
                                rounded_full
                            >
                                {Icon::new(IconName::Info)}
                            </InputGroupButton>
                        >
                            <PopoverContent
                                align={PopoverAlign::Start}
                                flex
                                flex_col
                                gap_1
                                rounded={theme.radius_xl}
                                text_size={theme.text_sm}
                            >
                                <div font_weight={FontWeight::MEDIUM}>"Your connection is not secure."</div>
                                <div>"You should not enter any sensitive information on this site."</div>
                            </PopoverContent>
                        </Popover>
                    </InputGroupAddon>
                    <InputGroupAddon pl_1p5>"https://"</InputGroupAddon>
                    <InputGroupInput />
                    <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                        <InputGroupButton
                            size={InputGroupButtonSize::IconExtraSmall}
                            rounded_full
                            on_click={cx.listener(|this, _, _, cx| {
                                this.favorite = !this.favorite;
                                cx.notify();
                            })}
                        >
                            {star}
                        </InputGroupButton>
                    </InputGroupAddon>
                </InputGroup>
                <InputGroup>
                    <InputGroupInput placeholder="Type to search..." />
                    <InputGroupAddon align={InputGroupAddonAlign::InlineEnd}>
                        <InputGroupButton variant={ButtonVariant::Secondary}>"Search"</InputGroupButton>
                    </InputGroupAddon>
                </InputGroup>
            </div>
        }
    }
}
