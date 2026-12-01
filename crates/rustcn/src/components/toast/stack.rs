//! The geometry of the stack of a [`Toaster`](super::Toaster): where each drawn toast goes,
//! collapsed behind the front toast or expanded into a list.

use gpui::{Pixels, px};

/// How far each toast behind the front one peeks above it (`--peek`).
const PEEK: Pixels = px(12.);

/// The gap between the toasts of an expanded stack (`--gap`).
const GAP: Pixels = px(12.);

/// How much smaller each toast behind the front one is (`--scale`).
const SHRINK_PER_INDEX: f32 = 0.1;

/// The place and size of one toast, from the top left corner of the stack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Slot {
    pub(super) top: Pixels,
    pub(super) inset: Pixels,
    pub(super) width: Pixels,
    pub(super) height: Pixels,
    pub(super) content_visible: bool,
}

/// The slots of the drawn toasts, front toast first, and the height of the whole stack.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Stack {
    pub(super) slots: Vec<Slot>,
    pub(super) height: Pixels,
}

/// The stack of toasts with the given heights, front toast first, `width` wide.
pub(super) fn stack(heights: &[Pixels], expanded: bool, width: Pixels) -> Stack {
    if expanded {
        expanded_stack(heights, width)
    } else {
        collapsed_stack(heights, width)
    }
}

/// Every toast at the height of the front toast, scaled down and peeking above it.
fn collapsed_stack(heights: &[Pixels], width: Pixels) -> Stack {
    let front = heights.first().copied().unwrap_or_default();
    let behind = heights.len().saturating_sub(1) as f32;
    let slots = (0..heights.len())
        .map(|index| {
            let scale = (1. - SHRINK_PER_INDEX * index as f32).max(0.);
            Slot {
                top: PEEK * (behind - index as f32),
                inset: (width - width * scale) / 2.,
                width: width * scale,
                height: front * scale,
                content_visible: index == 0,
            }
        })
        .collect();
    Stack {
        slots,
        height: front + PEEK * behind,
    }
}

/// Every toast at its own height and full width, stacked from the bottom with gaps.
fn expanded_stack(heights: &[Pixels], width: Pixels) -> Stack {
    let gaps = GAP * heights.len().saturating_sub(1) as f32;
    let height = heights
        .iter()
        .copied()
        .fold(gaps, |sum, height| sum + height);
    let mut offset = px(0.);
    let slots = heights
        .iter()
        .map(|&toast| {
            let slot = Slot {
                top: height - offset - toast,
                inset: px(0.),
                width,
                height: toast,
                content_visible: true,
            };
            offset += toast + GAP;
            slot
        })
        .collect();
    Stack { slots, height }
}

/// Whether the measured content height changed by a pixel or more. Smaller differences come
/// from pixel snapping, and following them would redraw forever.
pub(super) fn height_changed(stored: Option<Pixels>, measured: Pixels) -> bool {
    stored.is_none_or(|stored| (stored - measured).abs() >= px(1.))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(top: f32, inset: f32, width: f32, height: f32, content_visible: bool) -> Slot {
        Slot {
            top: px(top),
            inset: px(inset),
            width: px(width),
            height: px(height),
            content_visible,
        }
    }

    fn assert_close(actual: &Stack, expected: &Stack) {
        let close = |a: Pixels, b: Pixels| (a - b).abs() < px(0.001);
        assert!(close(actual.height, expected.height), "{actual:?}");
        assert_eq!(actual.slots.len(), expected.slots.len());
        for (a, b) in actual.slots.iter().zip(&expected.slots) {
            assert!(
                close(a.top, b.top)
                    && close(a.inset, b.inset)
                    && close(a.width, b.width)
                    && close(a.height, b.height)
                    && a.content_visible == b.content_visible,
                "{a:?} != {b:?}"
            );
        }
    }

    #[test]
    fn collapsed_stack_peeks_and_scales() {
        let heights = [px(62.), px(78.), px(62.)];
        let expected = Stack {
            slots: vec![
                slot(24., 0., 384., 62., true),
                slot(12., 19.2, 345.6, 55.8, false),
                slot(0., 38.4, 307.2, 49.6, false),
            ],
            height: px(86.),
        };
        assert_close(&stack(&heights, false, px(384.)), &expected);
    }

    #[test]
    fn expanded_stack_lists_toasts_with_12px_gaps() {
        let heights = [px(62.), px(78.), px(62.)];
        let expected = Stack {
            slots: vec![
                slot(164., 0., 384., 62., true),
                slot(74., 0., 384., 78., true),
                slot(0., 0., 384., 62., true),
            ],
            height: px(226.),
        };
        assert_close(&stack(&heights, true, px(384.)), &expected);
    }

    #[test]
    fn empty_stack_has_no_height() {
        assert_eq!(stack(&[], false, px(384.)).height, px(0.));
        assert_eq!(stack(&[], true, px(384.)).height, px(0.));
    }

    #[test]
    fn height_changes_below_a_pixel_are_ignored() {
        assert!(height_changed(None, px(60.)));
        assert!(!height_changed(Some(px(60.)), px(60.5)));
        assert!(height_changed(Some(px(60.)), px(76.)));
    }
}
