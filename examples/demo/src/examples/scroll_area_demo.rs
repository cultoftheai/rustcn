use gpui::{App, FontWeight, IntoElement, div, prelude::*, px, relative};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn scroll_area_demo(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let tags = (1..=50).rev().map(|i| format!("v1.2.0-beta.{i}"));
    markup! {
        <ScrollArea h={px(288.)} w={px(192.)} rounded={theme.radius_md} border_1 border_color={theme.border}>
            <div p_4 text_size={theme.text_sm}>
                <div mb_4 line_height={relative(1.)} font_weight={FontWeight::MEDIUM}>"Tags"</div>
                for tag in tags {
                    <div line_height={px(20.)}>{tag}</div>
                    <Separator my_2 />
                }
            </div>
        </ScrollArea>
    }
}
