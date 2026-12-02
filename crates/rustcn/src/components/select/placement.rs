//! Where the list of a [`Select`](super::Select) opens: over the trigger with the selected
//! item on it, or below the trigger, and how far it is scrolled.

use gpui::{Bounds, Pixels, Point, Size, point, px};

use super::ITEM_HEIGHT;

/// The space kept between the list and the window edges.
const MARGIN: Pixels = px(5.);
/// `min-w-36` of the list.
const MIN_WIDTH: Pixels = px(144.);
/// `sideOffset` of the list when it opens below the trigger.
const SIDE_OFFSET: Pixels = px(4.);

/// The window position, size and first scroll offset of the list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Placement {
    pub(super) origin: Point<Pixels>,
    pub(super) width: Pixels,
    pub(super) max_height: Pixels,
    pub(super) scroll: Pixels,
}

/// Places a list of `list_height` for a trigger at `trigger` in a window of `viewport`. With
/// `selected_top`, the top of the selected item inside the list, that item lies over the
/// trigger (`alignItemWithTrigger`); without it, the list opens below the trigger.
pub(super) fn placement(
    trigger: Bounds<Pixels>,
    viewport: Size<Pixels>,
    list_height: Pixels,
    selected_top: Option<Pixels>,
) -> Placement {
    let width = trigger.size.width.max(MIN_WIDTH);
    match selected_top {
        Some(selected_top) => aligned(trigger, viewport, list_height, selected_top, width),
        None => below(trigger, viewport, width),
    }
}

/// The selected item over the trigger, the list kept in the window and scrolled so the item
/// stays over the trigger when the list can scroll that far.
fn aligned(
    trigger: Bounds<Pixels>,
    viewport: Size<Pixels>,
    list_height: Pixels,
    selected_top: Pixels,
    width: Pixels,
) -> Placement {
    let max_height = viewport.height - MARGIN * 2.;
    let height = list_height.min(max_height);
    let item_top = trigger.top() + (trigger.size.height - ITEM_HEIGHT) / 2.;
    let top = (item_top - selected_top)
        .max(MARGIN)
        .min(viewport.height - MARGIN - height);
    let scroll = (selected_top - (item_top - top))
        .max(px(0.))
        .min(list_height - height);
    Placement {
        origin: point(trigger.left(), top),
        width,
        max_height,
        scroll,
    }
}

/// The list 4px below the trigger, centered on it.
fn below(trigger: Bounds<Pixels>, viewport: Size<Pixels>, width: Pixels) -> Placement {
    let y = trigger.bottom() + SIDE_OFFSET;
    Placement {
        origin: point(trigger.center().x - width / 2., y),
        width,
        max_height: viewport.height - MARGIN - y,
        scroll: px(0.),
    }
}

/// The scroll offset that shows the row at `row_top` of `row_height` in a view of
/// `view_height` scrolled by `scroll`: the row at the top of the view when it starts above
/// it, at its bottom when it ends below it, and `scroll` unchanged when it is visible.
pub(crate) fn reveal(
    scroll: Pixels,
    view_height: Pixels,
    row_top: Pixels,
    row_height: Pixels,
) -> Pixels {
    if row_top < scroll {
        row_top
    } else if row_top + row_height > scroll + view_height {
        row_top + row_height - view_height
    } else {
        scroll
    }
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    fn trigger() -> Bounds<Pixels> {
        Bounds::new(point(px(100.), px(200.)), size(px(192.), px(32.)))
    }

    #[test]
    fn aligned_placement_puts_the_selected_item_over_the_trigger() {
        let placed = placement(trigger(), size(px(800.), px(600.)), px(200.), Some(px(56.)));
        assert_eq!(
            placed,
            Placement {
                origin: point(px(100.), px(200. + 2. - 56.)),
                width: px(192.),
                max_height: px(590.),
                scroll: px(0.),
            }
        );
    }

    #[test]
    fn aligned_placement_stays_in_the_window_and_scrolls() {
        let near_top = Bounds::new(point(px(0.), px(10.)), size(px(100.), px(32.)));
        let placed = placement(near_top, size(px(800.), px(200.)), px(300.), Some(px(100.)));
        assert_eq!(placed.origin, point(px(0.), px(5.)));
        assert_eq!(placed.width, px(144.));
        assert_eq!(placed.scroll, px(100. - (12. - 5.)));

        let long = placement(
            trigger(),
            size(px(800.), px(400.)),
            px(1000.),
            Some(px(700.)),
        );
        assert_eq!(long.max_height, px(390.));
        assert_eq!(long.origin.y, px(5.));
        assert_eq!(long.scroll, px(700. - (202. - 5.)));

        let end = placement(
            trigger(),
            size(px(800.), px(400.)),
            px(1000.),
            Some(px(990.)),
        );
        assert_eq!(end.scroll, px(1000. - 390.));
    }

    #[test]
    fn placement_below_without_a_selected_item() {
        let placed = placement(trigger(), size(px(800.), px(600.)), px(200.), None);
        assert_eq!(
            placed,
            Placement {
                origin: point(px(100.), px(236.)),
                width: px(192.),
                max_height: px(600. - 5. - 236.),
                scroll: px(0.),
            }
        );
        let narrow = Bounds::new(point(px(100.), px(0.)), size(px(44.), px(32.)));
        let placed = placement(narrow, size(px(800.), px(600.)), px(200.), None);
        assert_eq!(placed.origin.x, px(122. - 72.));
    }

    #[test]
    fn reveal_scrolls_only_when_the_row_is_outside_the_view() {
        let row = px(28.);
        assert_eq!(reveal(px(100.), px(200.), px(150.), row), px(100.));
        assert_eq!(reveal(px(100.), px(200.), px(60.), row), px(60.));
        assert_eq!(reveal(px(100.), px(200.), px(290.), row), px(118.));
    }
}
