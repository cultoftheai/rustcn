//! Where the list of a [`Combobox`](super::Combobox) opens: below its anchor, as wide as the
//! anchor or the user width, and how high it and its scrolling list may grow.

use gpui::{Bounds, Pixels, Point, Size, point, px};

/// The space kept between the list and the window edges.
const MARGIN: Pixels = px(5.);
/// `min-w-36` of the list.
const MIN_WIDTH: Pixels = px(144.);
/// `min-w-[calc(var(--anchor-width)+--spacing(7))]`.
const EXTRA_WIDTH: Pixels = px(28.);
/// `sideOffset` of the list.
const SIDE_OFFSET: Pixels = px(6.);
/// `max-h-72` of the panel.
const MAX_HEIGHT: Pixels = px(288.);
/// `--spacing(9)` that the list keeps free for a search field.
const SEARCH_SPACE: Pixels = px(36.);

/// The window position of the list and the heights it may take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Placement {
    pub(super) origin: Point<Pixels>,
    /// The highest the panel grows.
    pub(super) max_height: Pixels,
    /// The highest the scrolling list inside the panel grows.
    pub(super) list_max_height: Pixels,
}

/// The width of the list: the user width or else the anchor width, at least the anchor width
/// plus 28px (the anchor width for chips) and 144px, and at most the viewport width less the
/// margins.
pub(super) fn content_width(
    anchor: Pixels,
    chips: bool,
    user: Option<Pixels>,
    viewport: Pixels,
) -> Pixels {
    let minimum = if chips { anchor } else { anchor + EXTRA_WIDTH };
    user.unwrap_or(anchor)
        .max(minimum)
        .max(MIN_WIDTH)
        .min(viewport - MARGIN * 2.)
}

/// Places a list of `width` 6px below `anchor`, its left edge moved by `align_offset`.
pub(super) fn placement(
    anchor: Bounds<Pixels>,
    viewport: Size<Pixels>,
    width: Pixels,
    align_offset: Pixels,
) -> Placement {
    let left = (anchor.left() + align_offset)
        .min(viewport.width - MARGIN - width)
        .max(MARGIN);
    let top = anchor.bottom() + SIDE_OFFSET;
    let available = (viewport.height - MARGIN - top).max(px(0.));
    Placement {
        origin: point(left, top),
        max_height: MAX_HEIGHT.min(available),
        list_max_height: (MAX_HEIGHT - SEARCH_SPACE)
            .min(available - SEARCH_SPACE)
            .max(px(0.)),
    }
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    #[test]
    fn content_width_follows_the_anchor_the_user_width_and_the_minimum() {
        let viewport = px(1000.);
        assert_eq!(content_width(px(214.), false, None, viewport), px(242.));
        assert_eq!(content_width(px(320.), true, None, viewport), px(320.));
        assert_eq!(
            content_width(px(214.), false, Some(px(240.)), viewport),
            px(242.)
        );
        assert_eq!(
            content_width(px(214.), false, Some(px(300.)), viewport),
            px(300.)
        );
        assert_eq!(content_width(px(60.), false, None, viewport), px(144.));
        assert_eq!(content_width(px(214.), false, None, px(200.)), px(190.));
    }

    #[test]
    fn placement_opens_6px_below_with_the_align_offset_and_caps_the_heights() {
        let anchor = Bounds::new(point(px(100.), px(100.)), size(px(214.), px(32.)));
        let placed = placement(anchor, size(px(800.), px(600.)), px(242.), px(-28.));
        assert_eq!(
            placed,
            Placement {
                origin: point(px(72.), px(138.)),
                max_height: px(288.),
                list_max_height: px(252.),
            }
        );
        let low = Bounds::new(point(px(0.), px(400.)), size(px(214.), px(32.)));
        let placed = placement(low, size(px(800.), px(600.)), px(242.), px(0.));
        assert_eq!(placed.origin, point(px(5.), px(438.)));
        assert_eq!(placed.max_height, px(157.));
        assert_eq!(placed.list_max_height, px(121.));
    }
}
