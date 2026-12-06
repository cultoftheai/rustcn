//! The widths that stand in for the breakpoints (`md:`, `lg:`) and the container queries
//! (`@container/main`, `@container/card`) of the block.

use gpui::{Pixels, px};

use super::SIDEBAR_WIDTH;

/// The margin of the inset on a window edge that the sidebar does not cover (`m-2`).
const INSET_MARGIN: Pixels = px(8.);

/// The gap between the section cards (`gap-4`).
const CARD_GAP: Pixels = px(16.);

/// The window width and the width of the main column, inside the inset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Layout {
    viewport: Pixels,
    main: Pixels,
}

impl Layout {
    /// The layout of a window `viewport` wide, beside an open or collapsed sidebar. Below
    /// 768px the sidebar is a sheet and the inset has no margin, so the main column fills the
    /// window.
    pub(super) fn new(viewport: Pixels, sidebar_open: bool) -> Self {
        let sidebar = if sidebar_open {
            SIDEBAR_WIDTH
        } else {
            INSET_MARGIN
        };
        let main = if viewport < px(768.) {
            viewport
        } else {
            viewport - sidebar - INSET_MARGIN
        };
        Self { viewport, main }
    }

    /// `md:`: the window is at least 768px wide.
    pub(super) fn medium(self) -> bool {
        self.viewport >= px(768.)
    }

    /// `lg:`: the window is at least 1024px wide.
    pub(super) fn large(self) -> bool {
        self.viewport >= px(1024.)
    }

    /// `sm:`: the window is at least 640px wide.
    pub(super) fn small(self) -> bool {
        self.viewport >= px(640.)
    }

    /// The horizontal padding of the page sections (`px-4 lg:px-6`).
    pub(super) fn padding(self) -> Pixels {
        if self.large() { px(24.) } else { px(16.) }
    }

    /// The width of a section that spans the main column, inside its padding.
    pub(super) fn section_width(self) -> Pixels {
        self.main - self.padding() * 2.
    }

    /// The columns of the section cards (`grid-cols-1 @xl/main:grid-cols-2
    /// @5xl/main:grid-cols-4`).
    pub(super) fn card_columns(self) -> u16 {
        if self.main >= px(1024.) {
            4
        } else if self.main >= px(576.) {
            2
        } else {
            1
        }
    }

    /// The width of one section card.
    pub(super) fn card_width(self) -> Pixels {
        let columns = f32::from(self.card_columns());
        (self.section_width() - CARD_GAP * (columns - 1.)) / columns
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_window_shows_four_section_cards() {
        let layout = Layout::new(px(1440.), true);
        assert_eq!(layout.section_width(), px(1096.));
        assert_eq!(layout.card_columns(), 4);
        assert_eq!(layout.card_width(), px(262.));
    }

    #[test]
    fn tablet_window_stacks_the_section_cards() {
        let layout = Layout::new(px(768.), true);
        assert!(layout.medium() && !layout.large());
        assert_eq!(layout.section_width(), px(440.));
        assert_eq!(layout.card_columns(), 1);
    }

    #[test]
    fn mobile_window_gives_the_whole_width_to_the_main_column() {
        let layout = Layout::new(px(480.), true);
        assert_eq!(layout.section_width(), px(448.));
        assert_eq!(layout.card_columns(), 1);
    }

    #[test]
    fn collapsed_sidebar_gives_its_width_to_the_main_column() {
        let layout = Layout::new(px(1000.), false);
        assert_eq!(layout.section_width(), px(952.));
        assert_eq!(layout.card_columns(), 2);
    }
}
