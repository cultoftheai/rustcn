//! Where a [`Tooltip`](super::Tooltip) opens next to its trigger, and where its arrow points.

use gpui::{Bounds, Pixels, Point, Size, point, px};

use super::{TooltipAlign, TooltipSide};
use crate::flip::{Side, flips};

/// Where the popup goes, from the side, align and offsets of a [`Tooltip`](super::Tooltip).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Placement {
    pub(super) side: TooltipSide,
    pub(super) align: TooltipAlign,
    pub(super) side_offset: Pixels,
    pub(super) align_offset: Pixels,
}

/// `placement` in a window of `viewport`. Like floating-ui's `flip`, the popup opens on the
/// opposite side when it does not fit on its side and the opposite side has more room.
pub(super) fn fitted(
    placement: Placement,
    trigger: Bounds<Pixels>,
    popup: Size<Pixels>,
    viewport: Size<Pixels>,
) -> Placement {
    Placement {
        side: fitted_side(placement, trigger, popup, viewport),
        ..placement
    }
}

/// The window position of the top left corner of the popup.
pub(super) fn origin(
    placement: Placement,
    trigger: Bounds<Pixels>,
    popup: Size<Pixels>,
) -> Point<Pixels> {
    let main = main_axis(placement, trigger, popup);
    match placement.side {
        TooltipSide::Top | TooltipSide::Bottom => {
            let x = cross_axis(
                placement,
                (trigger.left(), trigger.center().x, trigger.right()),
                popup.width,
            );
            point(x, main)
        }
        TooltipSide::Left | TooltipSide::Right => {
            let y = cross_axis(
                placement,
                (trigger.top(), trigger.center().y, trigger.bottom()),
                popup.height,
            );
            point(main, y)
        }
    }
}

/// The side of `placement`, or its opposite side when the popup flips.
fn fitted_side(
    placement: Placement,
    trigger: Bounds<Pixels>,
    popup: Size<Pixels>,
    viewport: Size<Pixels>,
) -> TooltipSide {
    let side = placement.side;
    if flips(
        flip_side(side),
        placement.side_offset,
        trigger,
        popup,
        viewport,
    ) {
        opposite(side)
    } else {
        side
    }
}

fn flip_side(side: TooltipSide) -> Side {
    match side {
        TooltipSide::Top => Side::Top,
        TooltipSide::Bottom => Side::Bottom,
        TooltipSide::Left => Side::Left,
        TooltipSide::Right => Side::Right,
    }
}

fn opposite(side: TooltipSide) -> TooltipSide {
    match side {
        TooltipSide::Top => TooltipSide::Bottom,
        TooltipSide::Bottom => TooltipSide::Top,
        TooltipSide::Left => TooltipSide::Right,
        TooltipSide::Right => TooltipSide::Left,
    }
}

/// The coordinate of the popup on the axis that leaves the trigger: `y` for the top and
/// bottom sides, `x` for the left and right sides.
fn main_axis(placement: Placement, trigger: Bounds<Pixels>, popup: Size<Pixels>) -> Pixels {
    let offset = placement.side_offset;
    match placement.side {
        TooltipSide::Top => trigger.top() - offset - popup.height,
        TooltipSide::Bottom => trigger.bottom() + offset,
        TooltipSide::Left => trigger.left() - offset - popup.width,
        TooltipSide::Right => trigger.right() + offset,
    }
}

/// The coordinate of the popup along the side of the trigger, from the start, center and end
/// of the trigger on that axis and the length of the popup. Like floating-ui, `Center`
/// ignores the align offset.
fn cross_axis(
    placement: Placement,
    (start, center, end): (Pixels, Pixels, Pixels),
    length: Pixels,
) -> Pixels {
    match placement.align {
        TooltipAlign::Start => start + placement.align_offset,
        TooltipAlign::Center => center - length / 2.,
        TooltipAlign::End => end - length - placement.align_offset,
    }
}

/// The three corners of the arrow, relative to the top left corner of the popup: two on the
/// edge that faces the trigger, then the tip that points at the trigger. The arrow is the
/// visible half of the 10px square of nova, turned 45 degrees: 10x4 on the top and bottom
/// edges, 12x5 on the left and right edges.
pub(super) fn arrow(side: TooltipSide, popup: Size<Pixels>) -> [Point<Pixels>; 3] {
    let (w, h) = (popup.width, popup.height);
    match side {
        TooltipSide::Top => [
            point(w / 2. - px(5.), h),
            point(w / 2. + px(5.), h),
            point(w / 2., h + px(4.)),
        ],
        TooltipSide::Bottom => [
            point(w / 2. - px(5.), px(0.)),
            point(w / 2. + px(5.), px(0.)),
            point(w / 2., px(-4.)),
        ],
        TooltipSide::Left => [
            point(w, h / 2. - px(6.)),
            point(w, h / 2. + px(6.)),
            point(w + px(5.), h / 2.),
        ],
        TooltipSide::Right => [
            point(px(0.), h / 2. - px(6.)),
            point(px(0.), h / 2. + px(6.)),
            point(px(-5.), h / 2.),
        ],
    }
}

#[cfg(test)]
mod tests {
    use gpui::size;

    use super::*;

    #[test]
    fn origin_follows_side_and_align() {
        let trigger = Bounds::new(point(px(400.), px(100.)), size(px(80.), px(32.)));
        let popup = size(px(120.), px(28.));
        let cases = [
            (TooltipSide::Top, TooltipAlign::Center, 4., 0., (380., 68.)),
            (
                TooltipSide::Bottom,
                TooltipAlign::Center,
                4.,
                0.,
                (380., 136.),
            ),
            (
                TooltipSide::Left,
                TooltipAlign::Center,
                4.,
                0.,
                (276., 102.),
            ),
            (
                TooltipSide::Right,
                TooltipAlign::Center,
                4.,
                0.,
                (484., 102.),
            ),
            (TooltipSide::Top, TooltipAlign::Start, 4., 0., (400., 68.)),
            (TooltipSide::Top, TooltipAlign::End, 4., 0., (360., 68.)),
            (
                TooltipSide::Right,
                TooltipAlign::Start,
                4.,
                0.,
                (484., 100.),
            ),
            (TooltipSide::Right, TooltipAlign::End, 4., 0., (484., 104.)),
            (TooltipSide::Top, TooltipAlign::Start, 4., 8., (408., 68.)),
            (TooltipSide::Top, TooltipAlign::End, 4., 8., (352., 68.)),
            (TooltipSide::Top, TooltipAlign::Center, 8., 0., (380., 64.)),
        ];
        for (side, align, side_offset, align_offset, (x, y)) in cases {
            let placement = Placement {
                side,
                align,
                side_offset: px(side_offset),
                align_offset: px(align_offset),
            };
            assert_eq!(
                origin(placement, trigger, popup),
                point(px(x), px(y)),
                "{side:?} {align:?} {side_offset} {align_offset}"
            );
        }
    }

    #[test]
    fn arrow_points_at_the_trigger() {
        let popup = size(px(120.), px(28.));
        let cases = [
            (TooltipSide::Top, [(55., 28.), (65., 28.), (60., 32.)]),
            (TooltipSide::Bottom, [(55., 0.), (65., 0.), (60., -4.)]),
            (TooltipSide::Left, [(120., 8.), (120., 20.), (125., 14.)]),
            (TooltipSide::Right, [(0., 8.), (0., 20.), (-5., 14.)]),
        ];
        for (side, corners) in cases {
            let expected = corners.map(|(x, y)| point(px(x), px(y)));
            assert_eq!(arrow(side, popup), expected, "{side:?}");
        }
    }
}
