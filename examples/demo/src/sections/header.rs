//! The page title with the light / dark switch.

use gpui::{Div, FontWeight, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

/// The title row: heading, mode badge and the theme switch.
pub fn header(theme: &Theme) -> Div {
    let dark = theme.mode() == ThemeMode::Dark;
    markup! {
        <div flex flex_wrap items_end justify_between gap_6>
            <div flex flex_col gap_2>
                <div flex items_center gap_3>
                    <div text_size={px(30.)} font_weight={FontWeight::BOLD}>"rsmarkup + shadcn for GPUI"</div>
                    <Badge variant={BadgeVariant::Outline}>{mode_name(theme.mode())}</Badge>
                </div>
                <div text_color={theme.muted_foreground}>
                    "JSX-like markup compiled to GPUI builder chains, styled with shadcn/ui tokens."
                </div>
            </div>
            <div flex items_center gap_3>
                <Label>"Dark mode"</Label>
                <Switch id="theme" checked={dark} on_change={|_, _, cx| Theme::toggle(cx)} />
            </div>
        </div>
    }
}

fn mode_name(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Light => "Light",
        ThemeMode::Dark => "Dark",
    }
}
