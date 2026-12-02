//! Where a [`PopoverContent`](super::PopoverContent) opens next to its trigger.

use gpui::{Bounds, Pixels, Point, Size, point};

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

/// The window position of the top left corner of the panel.
pub(super) fn origin(
    placement: Placement,
    trigger: Bounds<Pixels>,
    content: Size<Pixels>,
) -> Point<Pixels> {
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
    use gpui::{px, size};

    use super::*;

    #[test]
    fn origin_follows_side_and_align() {
        let trigger = Bounds::new(point(px(100.), px(100.)), size(px(80.), px(32.)));
        let content = size(px(256.), px(60.));
        let cases = [
            (
                PopoverSide::Bottom,
                PopoverAlign::Center,
                4.,
                4.,
                (12., 136.),
            ),
            (PopoverSide::Top, PopoverAlign::Center, 4., 4., (12., 36.)),
            (
                PopoverSide::Right,
                PopoverAlign::Center,
                4.,
                4.,
                (184., 86.),
            ),
            (
                PopoverSide::Left,
                PopoverAlign::Center,
                4.,
                4.,
                (-160., 86.),
            ),
            (
                PopoverSide::Bottom,
                PopoverAlign::Start,
                4.,
                4.,
                (104., 136.),
            ),
            (PopoverSide::Bottom, PopoverAlign::End, 4., 4., (-80., 136.)),
            (
                PopoverSide::Right,
                PopoverAlign::Start,
                4.,
                4.,
                (184., 104.),
            ),
            (PopoverSide::Right, PopoverAlign::End, 4., 4., (184., 68.)),
            (
                PopoverSide::Bottom,
                PopoverAlign::Start,
                8.,
                0.,
                (100., 140.),
            ),
            (
                PopoverSide::Bottom,
                PopoverAlign::Start,
                4.,
                0.,
                (100., 136.),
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
                origin(placement, trigger, content),
                point(px(x), px(y)),
                "{side:?} {align:?} {side_offset} {align_offset}"
            );
        }
    }
}
