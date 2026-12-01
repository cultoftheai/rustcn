//! Geist and Geist Mono, the `font-sans` and `font-mono` of the shadcn/ui docs. They are
//! under the SIL Open Font License, in `assets/fonts/OFL.txt`.

use std::borrow::Cow;

use gpui::{App, Result};

/// The family of the text font, `font-sans` in shadcn.
pub(crate) const FONT_SANS: &str = "Geist";
/// The family of the code font, `font-mono` in shadcn.
pub(crate) const FONT_MONO: &str = "Geist Mono";

/// The font files: the weights of Geist that the nova style uses, and Geist Mono.
const FONTS: [&[u8]; 5] = [
    include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Geist-Bold.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
];

/// Adds the fonts to the text system of the app.
pub(crate) fn register(cx: &App) -> Result<()> {
    let fonts = FONTS.iter().map(|bytes| Cow::Borrowed(*bytes)).collect();
    cx.text_system().add_fonts(fonts)
}

#[cfg(test)]
mod tests {
    use ttf_parser::{Face, name_id};

    use super::*;

    /// The family name that the text system registers a font file under.
    fn family(face: &Face) -> Option<String> {
        let names = face.names();
        let find = |id| {
            names
                .into_iter()
                .find(|name| name.name_id == id && name.is_unicode())
        };
        find(name_id::TYPOGRAPHIC_FAMILY)
            .or_else(|| find(name_id::FAMILY))
            .and_then(|name| name.to_string())
    }

    #[test]
    fn fonts_are_geist_in_four_weights_and_geist_mono() {
        let faces: Vec<_> = FONTS
            .iter()
            .map(|bytes| Face::parse(bytes, 0).expect("a valid font file"))
            .collect();
        let found: Vec<_> = faces
            .iter()
            .map(|face| {
                (
                    family(face).expect("a family name"),
                    face.weight().to_number(),
                )
            })
            .collect();
        let expected = [
            (FONT_SANS, 400),
            (FONT_SANS, 500),
            (FONT_SANS, 600),
            (FONT_SANS, 700),
            (FONT_MONO, 400),
        ]
        .map(|(family, weight)| (family.to_string(), weight));
        assert_eq!(found, expected);
    }
}
