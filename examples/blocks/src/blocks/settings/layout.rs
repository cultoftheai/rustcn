//! The widths that stand in for the breakpoints (`md:`, `lg:`) of the page, copied from
//! dashboard-01 without its card math.

use gpui::{Pixels, px};

/// The window width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Layout {
    viewport: Pixels,
}

impl Layout {
    /// The layout of a window `viewport` wide.
    pub(super) fn new(viewport: Pixels) -> Self {
        Self { viewport }
    }

    /// `md:`: the window is at least 768px wide.
    pub(super) fn medium(self) -> bool {
        self.viewport >= px(768.)
    }

    /// `lg:`: the window is at least 1024px wide.
    pub(super) fn large(self) -> bool {
        self.viewport >= px(1024.)
    }

    /// The horizontal padding of the page (`px-4 lg:px-6`).
    pub(super) fn padding(self) -> Pixels {
        if self.large() { px(24.) } else { px(16.) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padding_grows_from_1024px() {
        assert_eq!(Layout::new(px(1023.)).padding(), px(16.));
        assert_eq!(Layout::new(px(1024.)).padding(), px(24.));
    }

    #[test]
    fn medium_starts_at_768px() {
        assert!(!Layout::new(px(767.)).medium());
        assert!(Layout::new(px(768.)).medium());
    }
}
