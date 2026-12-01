use gpui::{App, FontWeight, HighlightStyle, IntoElement, StyledText, div, img, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const WORKS: [(&str, &str); 3] = [
    ("Ornella Binni", "images/photo-1465869185982.jpg"),
    ("Tom Byrom", "images/photo-1548516173.jpg"),
    ("Vladimir Malyavko", "images/photo-1494337480532.jpg"),
];

pub fn scroll_area_horizontal_demo(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    markup! {
        <ScrollArea horizontal_scrollbar=true w={px(384.)} rounded={theme.radius_md} border_1 border_color={theme.border} whitespace_nowrap>
            <div flex gap_4 p_4>
                for (artist, art) in WORKS {
                    <div flex_none>
                        <div overflow_hidden rounded={theme.radius_md}>
                            {img(cover_image(art, 3. / 4.))
                                .w(px(300.))
                                .h(px(400.))
                                .rounded(theme.radius_md)}
                        </div>
                        <div pt_2 text_size={theme.text_xs} text_color={theme.muted_foreground}>
                            {caption(artist, cx)}
                        </div>
                    </div>
                }
            </div>
        </ScrollArea>
    }
}

fn caption(artist: &str, cx: &App) -> StyledText {
    let text = format!("Photo by {artist}");
    let artist_range = text.len() - artist.len()..text.len();
    StyledText::new(text).with_highlights([(
        artist_range,
        HighlightStyle {
            font_weight: Some(FontWeight::SEMIBOLD),
            color: Some(cx.theme().foreground),
            ..Default::default()
        },
    )])
}
