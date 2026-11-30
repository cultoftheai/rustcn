//! The SVG files of the rustcn icons, embedded in the binary.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

use crate::icon::ICONS;

/// Serves the icons of [`IconName`](crate::IconName). Register it with
/// `Application::new().with_assets(rustcn::Assets)`.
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IconName;

    #[test]
    fn serves_icons_by_path() {
        let icon = Assets.load(IconName::ChevronDown.path()).ok().flatten();
        assert!(icon.is_some_and(|bytes| !bytes.is_empty()));
        assert!(Assets.load("icons/missing.svg").ok().flatten().is_none());
        assert_eq!(
            Assets.list("icons/").map(|paths| paths.len()).ok(),
            Some(ICONS.len())
        );
    }
}
