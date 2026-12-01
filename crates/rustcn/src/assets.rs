//! The SVG files of the rustcn icons, embedded in the binary.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

use crate::icon::ICONS;

/// The folder that serves every icon with its shape filled.
const FILLED: &str = "icons/filled/";

/// Serves the icons of [`IconName`](crate::IconName). Register it with
/// `Application::new().with_assets(rustcn::Assets)`.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(filled_icon(path).or_else(|| icon(path)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(ICONS
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| SharedString::from(*name))
            .collect())
    }
}

/// The lucide file of the icon at `path`.
fn icon(path: &str) -> Option<Cow<'static, [u8]>> {
    ICONS
        .iter()
        .find(|(name, _)| *name == path)
        .map(|(_, bytes)| Cow::Borrowed(*bytes))
}

/// The icon at `path` in [`FILLED`], derived from its lucide file.
fn filled_icon(path: &str) -> Option<Cow<'static, [u8]>> {
    let source = icon(&outlined_path(path)?)?;
    let svg = std::str::from_utf8(&source).ok()?;
    Some(Cow::Owned(fill(svg).into_bytes()))
}

/// The path of the lucide file that the filled icon at `path` derives from.
fn outlined_path(path: &str) -> Option<String> {
    path.strip_prefix(FILLED)
        .map(|file| format!("icons/{file}"))
}

/// Fills the shapes of a lucide SVG with the color of its strokes: its root
/// `fill="none"` becomes `fill="currentColor"`.
fn fill(svg: &str) -> String {
    svg.replacen(r#"fill="none""#, r#"fill="currentColor""#, 1)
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

    #[test]
    fn filled_path_maps_back_to_the_lucide_file() {
        assert_eq!(
            outlined_path(IconName::Bookmark.filled_path()).as_deref(),
            Some(IconName::Bookmark.path())
        );
        assert!(outlined_path(IconName::Bookmark.path()).is_none());
    }

    #[test]
    fn serves_filled_icon_with_current_color_fill() {
        let bytes = Assets.load(IconName::Bookmark.filled_path()).ok().flatten();
        let svg = String::from_utf8(bytes.unwrap_or_default().into_owned()).unwrap_or_default();
        assert!(svg.contains(r#"fill="currentColor""#));
        assert!(!svg.contains(r#"fill="none""#));
        assert!(svg.contains(r#"stroke="currentColor""#));
        assert!(
            Assets
                .load("icons/filled/missing.svg")
                .ok()
                .flatten()
                .is_none()
        );
    }
}
