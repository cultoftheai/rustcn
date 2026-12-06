//! Where a [`HoverCard`](super::HoverCard) opens next to its trigger.

use gpui::{Bounds, Pixels, Point, Size, point};

use super::{HoverCardAlign, HoverCardSide};
use crate::flip::{Side, flips};

/// Where the card goes, from the side, align and offsets of a [`HoverCard`](super::HoverCard).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Placement {
    pub(super) side: HoverCardSide,
    pub(super) align: HoverCardAlign,
    pub(super) side_offset: Pixels,
    pub(super) align_offset: Pixels,
}

/// The window position of the top left corner of the card, in a window of `viewport`.
/// Like floating-ui's `flip`, the card opens on the opposite side when it does not fit
/// on its side and the opposite side has more room.
pub(super) fn origin(
    placement: Placement,
    trigger: Bounds<Pixels>,
    card: Size<Pixels>,
    viewport: Size<Pixels>,
) -> Point<Pixels> {
    let placement = Placement {
        side: fitted_side(placement, trigger, card, viewport),
        ..placement
    };
    let main = main_axis(placement, trigger, card);
    match placement.side {
        HoverCardSide::Top | HoverCardSide::Bottom => {
            let x = cross_axis(
                placement,
                (trigger.left(), trigger.center().x, trigger.right()),
                card.width,
            );
            point(x, main)
        }
        HoverCardSide::Left | HoverCardSide::Right => {
            let y = cross_axis(
                placement,
                (trigger.top(), trigger.center().y, trigger.bottom()),
                card.height,
            );
            point(main, y)
        }
    }
}

/// The side of `placement`, or its opposite side when the card flips.
fn fitted_side(
    placement: Placement,
    trigger: Bounds<Pixels>,
    card: Size<Pixels>,
    viewport: Size<Pixels>,
) -> HoverCardSide {
    let side = placement.side;
    if flips(
        flip_side(side),
        placement.side_offset,
        trigger,
        card,
        viewport,
    ) {
        opposite(side)
    } else {
        side
    }
}

fn flip_side(side: HoverCardSide) -> Side {
    match side {
        HoverCardSide::Top => Side::Top,
        HoverCardSide::Bottom => Side::Bottom,
        HoverCardSide::Left => Side::Left,
        HoverCardSide::Right => Side::Right,
    }
}

fn opposite(side: HoverCardSide) -> HoverCardSide {
    match side {
        HoverCardSide::Top => HoverCardSide::Bottom,
        HoverCardSide::Bottom => HoverCardSide::Top,
        HoverCardSide::Left => HoverCardSide::Right,
        HoverCardSide::Right => HoverCardSide::Left,
    }
}

/// The coordinate of the card on the axis that leaves the trigger: `y` for the top and bottom
/// sides, `x` for the left and right sides.
fn main_axis(placement: Placement, trigger: Bounds<Pixels>, card: Size<Pixels>) -> Pixels {
    let offset = placement.side_offset;
    match placement.side {
        HoverCardSide::Bottom => trigger.bottom() + offset,
        HoverCardSide::Top => trigger.top() - offset - card.height,
        HoverCardSide::Right => trigger.right() + offset,
        HoverCardSide::Left => trigger.left() - offset - card.width,
    }
}

/// The coordinate of the card along the side of the trigger, from the start, center and end
/// of the trigger on that axis and the length of the card. Like floating-ui, `Center` ignores
/// the align offset.
fn cross_axis(
    placement: Placement,
    (start, center, end): (Pixels, Pixels, Pixels),
    length: Pixels,
) -> Pixels {
    match placement.align {
        HoverCardAlign::Start => start + placement.align_offset,
        HoverCardAlign::Center => center - length / 2.,
        HoverCardAlign::End => end - length - placement.align_offset,
    }
}

#[cfg(test)]
mod tests {
    use gpui::{px, size};

    use super::*;

    #[test]
    fn origin_follows_side_and_align() {
        let trigger = Bounds::new(point(px(400.), px(100.)), size(px(80.), px(32.)));
        let viewport = size(px(1000.), px(800.));
        let card = size(px(256.), px(60.));
        let cases = [
            (
                HoverCardSide::Bottom,
                HoverCardAlign::Center,
                4.,
                4.,
                (312., 136.),
            ),
            (
                HoverCardSide::Top,
                HoverCardAlign::Center,
                4.,
                4.,
                (312., 36.),
            ),
            (
                HoverCardSide::Right,
                HoverCardAlign::Center,
                4.,
                4.,
                (484., 86.),
            ),
            (
                HoverCardSide::Left,
                HoverCardAlign::Center,
                4.,
                4.,
                (140., 86.),
            ),
            (
                HoverCardSide::Bottom,
                HoverCardAlign::Start,
                4.,
                4.,
                (404., 136.),
            ),
            (
                HoverCardSide::Bottom,
                HoverCardAlign::End,
                4.,
                4.,
                (220., 136.),
            ),
            (
                HoverCardSide::Right,
                HoverCardAlign::Start,
                4.,
                4.,
                (484., 104.),
            ),
            (
                HoverCardSide::Right,
                HoverCardAlign::End,
                4.,
                4.,
                (484., 68.),
            ),
            (
                HoverCardSide::Bottom,
                HoverCardAlign::Start,
                8.,
                0.,
                (400., 140.),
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
                origin(placement, trigger, card, viewport),
                point(px(x), px(y)),
                "{side:?} {align:?} {side_offset} {align_offset}"
            );
        }
    }
}
