//! Where a [`DropdownMenu`](super::DropdownMenu) panel opens next to its anchor.

use gpui::{Bounds, Corner, Pixels, Point, point};

use super::{DropdownMenuAlign, DropdownMenuSide};

/// The corner of the panel and the window point it is anchored at: `side` picks the edge of
/// `anchor` the panel opens on, `side_offset` moves it away from that edge, `align` lines up
/// the start or end edges and `align_offset` moves the panel along the edge.
pub(super) fn placement(
    anchor: Bounds<Pixels>,
    side: DropdownMenuSide,
    align: DropdownMenuAlign,
    side_offset: Pixels,
    align_offset: Pixels,
) -> (Corner, Point<Pixels>) {
    let start = align == DropdownMenuAlign::Start;
    match side {
        DropdownMenuSide::Bottom | DropdownMenuSide::Top => {
            let below = side == DropdownMenuSide::Bottom;
            let y = if below {
                anchor.bottom() + side_offset
            } else {
                anchor.top() - side_offset
            };
            let x = if start { anchor.left() } else { anchor.right() } + align_offset;
            (corner(below, start), point(x, y))
        }
        DropdownMenuSide::Right | DropdownMenuSide::Left => {
            let right = side == DropdownMenuSide::Right;
            let x = if right {
                anchor.right() + side_offset
            } else {
                anchor.left() - side_offset
            };
            let y = if start { anchor.top() } else { anchor.bottom() } + align_offset;
            (corner(start, right), point(x, y))
        }
    }
}

/// The panel corner that touches the anchor point.
fn corner(top: bool, left: bool) -> Corner {
    match (top, left) {
        (true, true) => Corner::TopLeft,
        (true, false) => Corner::TopRight,
        (false, true) => Corner::BottomLeft,
        (false, false) => Corner::BottomRight,
    }
}

#[cfg(test)]
mod tests {
    use gpui::{px, size};

    use super::*;

    #[test]
    fn placement_follows_side_and_align() {
        let anchor = Bounds::new(point(px(100.), px(50.)), size(px(80.), px(32.)));
        let cases = [
            (
                DropdownMenuSide::Bottom,
                DropdownMenuAlign::Start,
                4.,
                0.,
                Corner::TopLeft,
                (100., 86.),
            ),
            (
                DropdownMenuSide::Bottom,
                DropdownMenuAlign::End,
                4.,
                0.,
                Corner::TopRight,
                (180., 86.),
            ),
            (
                DropdownMenuSide::Top,
                DropdownMenuAlign::Start,
                4.,
                0.,
                Corner::BottomLeft,
                (100., 46.),
            ),
            (
                DropdownMenuSide::Right,
                DropdownMenuAlign::Start,
                0.,
                -3.,
                Corner::TopLeft,
                (180., 47.),
            ),
            (
                DropdownMenuSide::Left,
                DropdownMenuAlign::End,
                4.,
                0.,
                Corner::BottomRight,
                (96., 82.),
            ),
        ];
        for (side, align, side_offset, align_offset, corner, (x, y)) in cases {
            assert_eq!(
                placement(anchor, side, align, px(side_offset), px(align_offset)),
                (corner, point(px(x), px(y))),
                "{side:?} {align:?}"
            );
        }
    }
}
