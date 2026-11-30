//! The button gallery and the click counter.

use gpui::{ClickEvent, Context, Div, Window, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

use super::section;
use crate::app::Demo;

const VARIANTS: [(ButtonVariant, &str); 6] = [
    (ButtonVariant::Primary, "Primary"),
    (ButtonVariant::Secondary, "Secondary"),
    (ButtonVariant::Destructive, "Destructive"),
    (ButtonVariant::Outline, "Outline"),
    (ButtonVariant::Ghost, "Ghost"),
    (ButtonVariant::Link, "Link"),
];

const SIZES: [(ButtonSize, &str); 4] = [
    (ButtonSize::Small, "Small"),
    (ButtonSize::Medium, "Medium"),
    (ButtonSize::Large, "Large"),
    (ButtonSize::Icon, "+"),
];

impl Demo {
    /// Every variant in every size, plus a disabled button and a click counter.
    pub(crate) fn render_buttons(&self, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let gallery = markup! {
            <div flex flex_col gap_4>
                for (row, (variant, name)) in VARIANTS.into_iter().enumerate() {
                    <div flex items_center gap_3>
                        <div w={px(110.)} text_sm text_color={theme.muted_foreground}>{name}</div>
                        for (column, (size, label)) in SIZES.into_iter().enumerate() {
                            <Button id={("button", row * SIZES.len() + column)} {variant} {size}>
                                {label}
                            </Button>
                        }
                    </div>
                }
                <Separator my_2 />
                <div flex items_center gap_3>
                    <Button variant={ButtonVariant::Outline} disabled=true>"Disabled"</Button>
                    <Button on_click={cx.listener(Self::count_click)}>"Click me"</Button>
                    <div text_sm text_color={theme.muted_foreground}>
                        {format!("Clicked {} times", self.clicks)}
                    </div>
                </div>
            </div>
        };
        section(
            "Buttons",
            "Every ButtonVariant × ButtonSize, generated with nested for loops.",
            gallery,
            theme,
        )
    }

    fn count_click(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.clicks += 1;
        cx.notify();
    }
}
