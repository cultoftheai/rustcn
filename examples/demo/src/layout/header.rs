//! The top bar: the library name, the main links and the theme toggle.

use gpui::{Context, Div, FontWeight, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use crate::docs::Docs;
use crate::pages;

impl Docs {
    pub(crate) fn render_header(&self, cx: &Context<Self>) -> Div {
        markup! {
            <div
                flex
                flex_none
                items_center
                justify_between
                h={px(56.)}
                px_6
                border_b_1
                border_color={cx.theme().border}
            >
                <div flex items_center gap_4>
                    <div px_2 font_weight={FontWeight::SEMIBOLD}>"rustcn"</div>
                    <div flex items_center gap_1>
                        <Button
                            variant={ButtonVariant::Ghost}
                            size={ButtonSize::Small}
                            on_click={cx.listener(|this, _, _, cx| this.open(pages::INTRODUCTION, cx))}
                        >
                            "Docs"
                        </Button>
                        <Button
                            variant={ButtonVariant::Ghost}
                            size={ButtonSize::Small}
                            on_click={cx.listener(|this, _, _, cx| this.open(pages::COMPONENTS, cx))}
                        >
                            "Components"
                        </Button>
                    </div>
                </div>
                <Button
                    variant={ButtonVariant::Ghost}
                    size={ButtonSize::Icon}
                    on_click={|_, _, cx| Theme::toggle(cx)}
                >
                    "◐"
                </Button>
            </div>
        }
    }
}
