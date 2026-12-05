//! Where a [`PopoverContent`](super::PopoverContent) opens next to its trigger.

use gpui::{Bounds, Pixels, Point, Size, point, px};

use super::{PopoverAlign, PopoverSide};

/// Where the panel goes, from the side, align and offsets of a
/// [`PopoverContent`](super::PopoverContent).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Placement {
    pub(super) side: PopoverSide,
    pub(super) align: PopoverAlign,
    pub(super) side_offset: Pixels,
    pub(super) align_offset: Pixels,
}

/// The space kept between the panel and the window edges, like Base UI's
/// `collisionPadding`.
pub(super) const MARGIN: Pixels = px(5.);

/// The window position of the top left corner of the panel, in a window of `viewport`. Like
/// floating-ui's `flip`, the panel opens on the opposite side when it does not fit on its
/// side and the opposite side has more room.
pub(super) fn origin(
    placement: Placement,
    trigger: Bounds<Pixels>,
    content: Size<Pixels>,
    viewport: Size<Pixels>,
) -> Point<Pixels> {
    let placement = Placement {
        side: fitted_side(placement, trigger, content, viewport),
        ..placement
    };
    let main = main_axis(placement, trigger, content);
    match placement.side {
        PopoverSide::Top | PopoverSide::Bottom => {
            let x = cross_axis(
                placement,
                (trigger.left(), trigger.center().x, trigger.right()),
                content.width,
            );
            point(x, main)
        }
        PopoverSide::Left | PopoverSide::Right => {
            let y = cross_axis(
                placement,
                (trigger.top(), trigger.center().y, trigger.bottom()),
                content.height,
            );
            point(main, y)
        }
    }
}

/// The side of `placement`, or its opposite side when the panel overflows the window on it
/// and the opposite side has more room.
fn fitted_side(
    placement: Placement,
    trigger: Bounds<Pixels>,
    content: Size<Pixels>,
    viewport: Size<Pixels>,
) -> PopoverSide {
    let side = placement.side;
    let opposite = opposite(side);
    let needed = placement.side_offset + extent(side, content) + MARGIN;
    let (room, opposite_room) = (
        room(side, trigger, viewport),
        room(opposite, trigger, viewport),
    );
    if room >= needed || opposite_room <= room {
        side
    } else {
        opposite
    }
}

fn opposite(side: PopoverSide) -> PopoverSide {
    match side {
        PopoverSide::Top => PopoverSide::Bottom,
        PopoverSide::Bottom => PopoverSide::Top,
        PopoverSide::Left => PopoverSide::Right,
        PopoverSide::Right => PopoverSide::Left,
    }
}

/// The length of the panel on the axis that leaves the trigger.
fn extent(side: PopoverSide, content: Size<Pixels>) -> Pixels {
    match side {
        PopoverSide::Top | PopoverSide::Bottom => content.height,
        PopoverSide::Left | PopoverSide::Right => content.width,
    }
}

/// The space between the trigger and the window edge on `side`.
fn room(side: PopoverSide, trigger: Bounds<Pixels>, viewport: Size<Pixels>) -> Pixels {
    match side {
        PopoverSide::Top => trigger.top(),
        PopoverSide::Bottom => viewport.height - trigger.bottom(),
        PopoverSide::Left => trigger.left(),
        PopoverSide::Right => viewport.width - trigger.right(),
    }
}

/// The coordinate of the panel on the axis that leaves the trigger: `y` for the top and
/// bottom sides, `x` for the left and right sides.
fn main_axis(placement: Placement, trigger: Bounds<Pixels>, content: Size<Pixels>) -> Pixels {
    let offset = placement.side_offset;
    match placement.side {
        PopoverSide::Bottom => trigger.bottom() + offset,
        PopoverSide::Top => trigger.top() - offset - content.height,
        PopoverSide::Right => trigger.right() + offset,
        PopoverSide::Left => trigger.left() - offset - content.width,
    }
}

/// The coordinate of the panel along the side of the trigger, from the start, center and end
/// of the trigger on that axis and the length of the panel. Like floating-ui, `Center`
/// ignores the align offset.
fn cross_axis(
    placement: Placement,
    (start, center, end): (Pixels, Pixels, Pixels),
    length: Pixels,
) -> Pixels {
    match placement.align {
        PopoverAlign::Start => start + placement.align_offset,
        PopoverAlign::Center => center - length / 2.,
        PopoverAlign::End => end - length - placement.align_offset,
    }
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    #[test]
    fn origin_follows_side_and_align() {
        let trigger = Bounds::new(point(px(400.), px(100.)), size(px(80.), px(32.)));
        let content = size(px(256.), px(60.));
        let viewport = size(px(1000.), px(800.));
        let cases = [
            (
                PopoverSide::Bottom,
                PopoverAlign::Center,
                4.,
                4.,
                (312., 136.),
            ),
            (PopoverSide::Top, PopoverAlign::Center, 4., 4., (312., 36.)),
            (
                PopoverSide::Right,
                PopoverAlign::Center,
                4.,
                4.,
                (484., 86.),
            ),
            (PopoverSide::Left, PopoverAlign::Center, 4., 4., (140., 86.)),
            (
                PopoverSide::Bottom,
                PopoverAlign::Start,
                4.,
                4.,
                (404., 136.),
            ),
            (PopoverSide::Bottom, PopoverAlign::End, 4., 4., (220., 136.)),
            (
                PopoverSide::Right,
                PopoverAlign::Start,
                4.,
                4.,
                (484., 104.),
            ),
            (PopoverSide::Right, PopoverAlign::End, 4., 4., (484., 68.)),
            (
                PopoverSide::Bottom,
                PopoverAlign::Start,
                8.,
                0.,
                (400., 140.),
            ),
            (
                PopoverSide::Bottom,
                PopoverAlign::Start,
                4.,
                0.,
                (400., 136.),
            ),
        ];
        for (side, align, side_offset, align_offset, (x, y)) in cases {
            let placement = Placement {
                side,
                align,
                side_offset: px(side_offset),
                align_offset: px(align_offset),
            };
            assert_eq!(
                origin(placement, trigger, content, viewport),
                point(px(x), px(y)),
                "{side:?} {align:?} {side_offset} {align_offset}"
            );
        }
    }

    #[test]
    fn origin_flips_to_the_side_with_more_room() {
        let viewport = size(px(800.), px(600.));
        let content = size(px(288.), px(120.));
        let placement = |side| Placement {
            side,
            align: PopoverAlign::Center,
            side_offset: px(4.),
            align_offset: px(0.),
        };
        let near_bottom = Bounds::new(point(px(400.), px(528.)), size(px(32.), px(32.)));
        assert_eq!(
            origin(
                placement(PopoverSide::Bottom),
                near_bottom,
                content,
                viewport
            ),
            point(px(272.), px(404.))
        );
        let near_top = Bounds::new(point(px(400.), px(40.)), size(px(32.), px(32.)));
        assert_eq!(
            origin(placement(PopoverSide::Top), near_top, content, viewport),
            point(px(272.), px(76.))
        );
        let near_right = Bounds::new(point(px(700.), px(300.)), size(px(32.), px(32.)));
        assert_eq!(
            origin(placement(PopoverSide::Right), near_right, content, viewport),
            point(px(408.), px(256.))
        );
        let cramped = size(px(800.), px(160.));
        let high = Bounds::new(point(px(400.), px(20.)), size(px(32.), px(32.)));
        assert_eq!(
            origin(placement(PopoverSide::Bottom), high, content, cramped),
            point(px(272.), px(56.))
        );
    }
}
