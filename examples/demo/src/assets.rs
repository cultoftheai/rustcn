//! The images of the examples, embedded in the binary and served next to the rustcn icons.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

/// Embeds `assets/<path>` files as `(path, bytes)` pairs.
macro_rules! images {
    ($($path:literal),* $(,)?) => {
        [$(($path, include_bytes!(concat!("../assets/", $path)) as &[u8])),*]
    };
}

/// The local copies of the images that the shadcn examples load from the web, and the
/// drawings that they inline as SVG. Examples show them with `img("images/<file>")`, and the
/// drawings with `svg().path("images/<file>")`.
const IMAGES: [(&str, &[u8]); 23] = images![
    "images/avatar-02.png",
    "images/avatar-03.png",
    "images/avatar-10.png",
    "images/chart-tooltip-indicator-arrow.svg",
    "images/chart-tooltip-label-arrow.svg",
    "images/chart-tooltip-name-arrow.svg",
    "images/coffee-shop-conversations.png",
    "images/digital-rain.png",
    "images/evilrabbit.png",
    "images/maxleiter.png",
    "images/midnight-city-lights.png",
    "images/photo-1465869185982.jpg",
    "images/photo-1494337480532.jpg",
    "images/photo-1497215728101.jpg",
    "images/photo-1497366754035.jpg",
    "images/photo-1497366811353.jpg",
    "images/photo-1548516173.jpg",
    "images/photo-1602146057681.jpg",
    "images/photo-1610280777472.jpg",
    "images/photo-1650804068570.jpg",
    "images/pranathip.png",
    "images/shadcn.jpg",
    "images/shadcn1.png",
];

/// Serves [`IMAGES`] and the icons of [`rustcn::Assets`].
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match IMAGES.iter().find(|(name, _)| *name == path) {
            Some((_, bytes)) => Ok(Some(Cow::Borrowed(*bytes))),
            None => rustcn::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let images = IMAGES
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| SharedString::from(*name));
        Ok(images.chain(rustcn::Assets.list(path)?).collect())
    }
}

#[cfg(test)]
mod tests {
    use rustcn::IconName;

    use super::*;

    #[test]
    fn serves_images_and_icons() {
        let image = Assets.load("images/shadcn.jpg").ok().flatten();
        let icon = Assets.load(IconName::ChevronDown.path()).ok().flatten();
        assert!(image.is_some_and(|bytes| !bytes.is_empty()));
        assert!(icon.is_some_and(|bytes| !bytes.is_empty()));
        assert!(Assets.load("images/missing.png").ok().flatten().is_none());
        assert_eq!(
            Assets.list("images/").map(|paths| paths.len()).ok(),
            Some(IMAGES.len())
        );
    }
}
