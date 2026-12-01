use gpui::{App, FontWeight, IntoElement, div, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn separator_menu(cx: &App) -> impl IntoElement {
    markup! {
        <div flex items_center gap_4 text_size={cx.theme().text_sm} line_height={px(20.)}>
            <div flex flex_col gap_1>
                <div font_weight={FontWeight::MEDIUM}>"Settings"</div>
                <div text_size={cx.theme().text_xs} line_height={px(16.)} text_color={cx.theme().muted_foreground}>
                    "Manage preferences"
                </div>
            </div>
            <Separator orientation={SeparatorOrientation::Vertical} />
            <div flex flex_col gap_1>
                <div font_weight={FontWeight::MEDIUM}>"Account"</div>
                <div text_size={cx.theme().text_xs} line_height={px(16.)} text_color={cx.theme().muted_foreground}>
                    "Profile & security"
                </div>
            </div>
            <Separator orientation={SeparatorOrientation::Vertical} />
            <div flex flex_col gap_1>
                <div font_weight={FontWeight::MEDIUM}>"Help"</div>
                <div text_size={cx.theme().text_xs} line_height={px(16.)} text_color={cx.theme().muted_foreground}>
                    "Support & docs"
                </div>
            </div>
        </div>
    }
}
