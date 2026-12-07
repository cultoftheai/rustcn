//! Geist and Geist Mono, the `font-sans` and `font-mono` of the shadcn/ui docs. They are
//! under the SIL Open Font License, in `assets/fonts/OFL.txt`.

use std::borrow::Cow;

use gpui::{App, Result};

/// The family of the text font, `font-sans` in shadcn.
pub(crate) const FONT_SANS: &str = "Geist";
/// The family of the code font, `font-mono` in shadcn.
pub(crate) const FONT_MONO: &str = "Geist Mono";

/// The font files: the weights of Geist that the nova style uses, Geist Italic, and Geist Mono
/// in regular and semibold.
const FONTS: [&[u8]; 9] = [
    include_bytes!("../assets/fonts/Geist-Light.ttf"),
    include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Geist-Bold.ttf"),
    include_bytes!("../assets/fonts/Geist-ExtraBold.ttf"),
    include_bytes!("../assets/fonts/Geist-Italic.ttf"),
    include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
    include_bytes!("../assets/fonts/GeistMono-SemiBold.ttf"),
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
    fn fonts_are_geist_and_geist_mono() {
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
                    face.is_italic(),
                )
            })
            .collect();
        let expected = [
            (FONT_SANS, 300, false),
            (FONT_SANS, 400, false),
            (FONT_SANS, 500, false),
            (FONT_SANS, 600, false),
            (FONT_SANS, 700, false),
            (FONT_SANS, 800, false),
            (FONT_SANS, 400, true),
            (FONT_MONO, 400, false),
            (FONT_MONO, 600, false),
        ]
        .map(|(family, weight, italic)| (family.to_string(), weight, italic));
        assert_eq!(found, expected);
    }
}
