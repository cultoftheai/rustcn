//! The side flip of panels that open next to their trigger (popover, hover card, tooltip),
//! like floating-ui's `flip`.

use gpui::{Bounds, Pixels, Size, px};

/// The space kept between a panel and the window edges, like Base UI's `collisionPadding`.
pub(crate) const MARGIN: Pixels = px(5.);

/// The side of a trigger a panel opens on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

/// Whether a panel of size `content`, `side_offset` away from `trigger` on `side`, opens on the
/// opposite side instead: it overflows the window of size `viewport` on `side`, and the
/// opposite side has more room.
pub(crate) fn flips(
    side: Side,
    side_offset: Pixels,
    trigger: Bounds<Pixels>,
    content: Size<Pixels>,
    viewport: Size<Pixels>,
) -> bool {
    let needed = side_offset + extent(side, content) + MARGIN;
    let available = room(side, trigger, viewport);
    available < needed && room(opposite(side), trigger, viewport) > available
}

fn opposite(side: Side) -> Side {
    match side {
        Side::Top => Side::Bottom,
        Side::Bottom => Side::Top,
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}

/// The length of the panel on the axis that leaves the trigger.
fn extent(side: Side, content: Size<Pixels>) -> Pixels {
    match side {
        Side::Top | Side::Bottom => content.height,
        Side::Left | Side::Right => content.width,
    }
}

/// The space between the trigger and the window edge on `side`.
fn room(side: Side, trigger: Bounds<Pixels>, viewport: Size<Pixels>) -> Pixels {
    match side {
        Side::Top => trigger.top(),
        Side::Bottom => viewport.height - trigger.bottom(),
        Side::Left => trigger.left(),
        Side::Right => viewport.width - trigger.right(),
    }
}
