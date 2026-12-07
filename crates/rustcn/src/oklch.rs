//! OKLCH color math: CSS relative colors (`oklch(from color l c h)`) and
//! `color-mix(in oklch, ...)`, shared by the bubble variants and the shimmer.

use gpui::{Hsla, Rgba};

/// Below this chroma a color is gray and its hue is powerless.
const ACHROMATIC: f32 = 1e-4;

/// A color in OKLCH, with the hue in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Oklch {
    l: f32,
    c: f32,
    h: f32,
    alpha: f32,
}

/// `oklch(from color lightness calc(c * chroma_scale) h)`: the color with a new OKLCH
/// lightness and its chroma scaled. Keeps the alpha.
pub(crate) fn tint(color: Hsla, lightness: f32, chroma_scale: f32) -> Hsla {
    let source = Oklch::from_hsla(color);
    let chroma = if source.is_gray() {
        0.
    } else {
        source.c * chroma_scale
    };
    Oklch {
        l: lightness,
        c: chroma,
        ..source
    }
    .to_hsla()
}

/// The OKLCH lightness of a color, from 0 to 1.
pub(crate) fn lightness(color: Hsla) -> f32 {
    Oklch::from_hsla(color).l
}

/// `color-mix(in oklch, from, to amount)`: `amount` (0 to 1) of `to` mixed into `from`.
pub(crate) fn mix(from: Hsla, to: Hsla, amount: f32) -> Hsla {
    let (from, to) = (Oklch::from_hsla(from), Oklch::from_hsla(to));
    let (from_hue, to_hue) = interpolation_hues(from, to);
    Oklch {
        l: lerp(from.l, to.l, amount),
        c: lerp(from.c, to.c, amount),
        h: lerp_hue(from_hue, to_hue, amount),
        alpha: lerp(from.alpha, to.alpha, amount),
    }
    .to_hsla()
}

impl Oklch {
    fn from_hsla(color: Hsla) -> Self {
        let rgba = Rgba::from(color);
        let [l, a, b] = linear_to_oklab([to_linear(rgba.r), to_linear(rgba.g), to_linear(rgba.b)]);
        Self {
            l,
            c: a.hypot(b),
            h: b.atan2(a).to_degrees().rem_euclid(360.),
            alpha: rgba.a,
        }
    }

    fn to_hsla(self) -> Hsla {
        let hue = self.h.to_radians();
        let [r, g, b] = oklab_to_linear([self.l, self.c * hue.cos(), self.c * hue.sin()]);
        Hsla::from(Rgba {
            r: to_srgb(r),
            g: to_srgb(g),
            b: to_srgb(b),
            a: self.alpha,
        })
    }

    fn is_gray(self) -> bool {
        self.c < ACHROMATIC
    }
}

/// The hues to interpolate between: a gray takes the hue of the other color, or 0 when both
/// are gray.
fn interpolation_hues(from: Oklch, to: Oklch) -> (f32, f32) {
    match (from.is_gray(), to.is_gray()) {
        (true, true) => (0., 0.),
        (true, false) => (to.h, to.h),
        (false, true) => (from.h, from.h),
        (false, false) => (from.h, to.h),
    }
}

fn lerp(from: f32, to: f32, amount: f32) -> f32 {
    from + (to - from) * amount
}

/// Interpolates two hues in degrees along the shorter arc.
fn lerp_hue(from: f32, to: f32, amount: f32) -> f32 {
    let delta = (to - from + 180.).rem_euclid(360.) - 180.;
    (from + delta * amount).rem_euclid(360.)
}

/// The sRGB transfer function, from an encoded channel to linear light.
fn to_linear(channel: f32) -> f32 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

/// The inverse sRGB transfer function, clamped to 0..1.
fn to_srgb(channel: f32) -> f32 {
    let encoded = if channel <= 0.003_130_8 {
        channel * 12.92
    } else {
        1.055 * channel.powf(1. / 2.4) - 0.055
    };
    encoded.clamp(0., 1.)
}

/// Björn Ottosson's conversion from linear sRGB to OKLab.
fn linear_to_oklab([r, g, b]: [f32; 3]) -> [f32; 3] {
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// Björn Ottosson's conversion from OKLab to linear sRGB.
fn oklab_to_linear([lightness, a, b]: [f32; 3]) -> [f32; 3] {
    let l = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

#[cfg(test)]
mod tests {
    use gpui::hsla;

    use super::*;

    fn gray(lightness: f32) -> Hsla {
        hsla(0., 0., lightness, 1.)
    }

    fn assert_gray(actual: Hsla, lightness: f32) {
        assert!(actual.s.abs() < 0.002, "{actual:?} is not gray");
        assert!(
            (actual.l - lightness).abs() < 0.002,
            "{actual:?} is not {lightness}"
        );
        assert_eq!(actual.a, 1.);
    }

    #[test]
    fn tint_of_black_is_a_neutral_gray() {
        let light_primary = gray(0.);
        let dark_primary = gray(0.898);
        assert_gray(tint(light_primary, 0.93, 0.4), 0.909);
        assert_gray(tint(light_primary, 0.88, 0.5), 0.844);
        assert_gray(tint(dark_primary, 0.3, 0.4), 0.179);
        assert_gray(tint(dark_primary, 0.35, 0.5), 0.229);
    }

    #[test]
    fn tint_keeps_the_hue_of_a_color() {
        let blue = hsla(220. / 360., 0.9, 0.5, 1.);
        let source = Oklch::from_hsla(blue);
        let tinted = Oklch::from_hsla(tint(blue, 0.6, 0.4));
        assert!((tinted.h - source.h).abs() < 0.5, "{source:?} {tinted:?}");
        assert!((tinted.l - 0.6).abs() < 0.002, "{tinted:?}");
        assert!((tinted.c - source.c * 0.4).abs() < 0.002, "{tinted:?}");
    }

    #[test]
    fn mix_moves_toward_the_second_color() {
        let light_secondary = gray(0.961);
        let light_foreground = gray(0.);
        let dark_secondary = gray(0.149);
        let dark_foreground = gray(0.98);
        assert_gray(mix(light_secondary, light_foreground, 0.05), 0.898);
        assert_gray(mix(dark_secondary, dark_foreground, 0.05), 0.184);
        assert_gray(mix(light_secondary, light_foreground, 0.), 0.961);
    }

    #[test]
    fn lightness_is_the_oklch_lightness() {
        assert!((lightness(gray(0.)) - 0.).abs() < 1e-3);
        assert!((lightness(gray(1.)) - 1.).abs() < 1e-3);
        assert!((lightness(tint(gray(0.5), 0.7, 1.)) - 0.7).abs() < 1e-3);
    }

    #[test]
    fn hue_interpolates_along_the_shorter_arc() {
        assert!((lerp_hue(350., 10., 0.5) - 0.).abs() < 1e-3);
        assert!((lerp_hue(10., 350., 0.25) - 5.).abs() < 1e-3);
        assert!((lerp_hue(90., 180., 0.5) - 135.).abs() < 1e-3);
    }
}
