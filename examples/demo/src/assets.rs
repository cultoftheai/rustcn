//! The icons of the examples, embedded in the binary.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

const ICONS: [(&str, &[u8]); 3] = [
    (
        "icons/bluetooth.svg",
        include_bytes!("../assets/icons/bluetooth.svg"),
    ),
    (
        "icons/circle-fading-plus.svg",
        include_bytes!("../assets/icons/circle-fading-plus.svg"),
    ),
    (
        "icons/trash.svg",
        include_bytes!("../assets/icons/trash.svg"),
    ),
];

/// Serves the lucide icons under `icons/`.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(ICONS
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(ICONS
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| SharedString::from(*name))
            .collect())
    }
}
