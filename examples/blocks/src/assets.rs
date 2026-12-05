//! The images and brand logos of the blocks, embedded in the binary and served next to the
//! rustcn icons.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

/// Embeds `assets/<path>` files as `(path, bytes)` pairs.
macro_rules! assets {
    ($($path:literal),* $(,)?) => {
        [$(($path, include_bytes!(concat!("../assets/", $path)) as &[u8])),*]
    };
}

/// The local copies of the images and logos the shadcn blocks show. Blocks show them with
/// `img("images/<file>")` and `svg().path("icons/brand/<file>")`.
const ASSETS: [(&str, &[u8]); 5] = assets![
    "icons/brand/apple.svg",
    "icons/brand/github.svg",
    "icons/brand/google.svg",
    "icons/brand/meta.svg",
    "images/placeholder.svg",
    "images/shadcn.jpg",
];

/// Serves [`ASSETS`] and the icons of [`rustcn::Assets`].
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match ASSETS.iter().find(|(name, _)| *name == path) {
            Some((_, bytes)) => Ok(Some(Cow::Borrowed(*bytes))),
            None => rustcn::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let assets = ASSETS
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| SharedString::from(*name));
        Ok(assets.chain(rustcn::Assets.list(path)?).collect())
    }
}

#[cfg(test)]
mod tests {
    use rustcn::IconName;

    use super::*;

    #[test]
    fn serves_images_logos_and_icons() {
        let image = Assets.load("images/placeholder.svg").ok().flatten();
        let logo = Assets.load("icons/brand/apple.svg").ok().flatten();
        let icon = Assets.load(IconName::ChevronDown.path()).ok().flatten();
        assert!(image.is_some_and(|bytes| !bytes.is_empty()));
        assert!(logo.is_some_and(|bytes| !bytes.is_empty()));
        assert!(icon.is_some_and(|bytes| !bytes.is_empty()));
        assert!(Assets.load("images/missing.png").ok().flatten().is_none());
        assert_eq!(
            Assets.list("icons/brand/").map(|paths| paths.len()).ok(),
            Some(4)
        );
    }
}
