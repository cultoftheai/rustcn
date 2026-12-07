//! The enter animation of an animated [`QuestionnaireItem`](super::QuestionnaireItem), like
//! `animate-in fade-in-0 slide-in-from-bottom-2 duration-300`.

use std::time::Duration;

use gpui::{Animation, AnimationElement, AnimationExt, Div, ElementId, Pixels, Styled, px};

/// The length of the animation, like `duration-300`.
const DURATION: Duration = Duration::from_millis(300);

/// How far below its place the item starts, like `slide-in-from-bottom-2`.
const OFFSET: Pixels = px(8.);

/// One run of [`DURATION`], eased like the CSS `ease` of `animate-in`.
fn animation() -> Animation {
    Animation::new(DURATION).with_easing(ease)
}

/// CSS `ease`, approximated by a quadratic ease-out: fast at the start, slow at the end.
fn ease(progress: f32) -> f32 {
    1. - (1. - progress).powi(2)
}

/// The distance below its place after `delta` (0 to 1) of the animation.
fn offset(delta: f32) -> Pixels {
    OFFSET * (1. - delta)
}

/// Fades `item` in from transparent and slides it up from [`OFFSET`] below its place. The
/// animation runs again each time the item is rendered after a frame without it.
pub(super) fn enter(item: Div, id: ElementId) -> AnimationElement<Div> {
    item.with_animation(id, animation(), |item, delta| {
        item.opacity(delta).relative().top(offset(delta))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_once_for_300ms() {
        let animation = animation();
        assert_eq!(animation.duration, Duration::from_millis(300));
        assert!(animation.oneshot);
    }

    #[test]
    fn eases_out() {
        assert_eq!(ease(0.), 0.);
        assert_eq!(ease(0.5), 0.75);
        assert_eq!(ease(1.), 1.);
    }

    #[test]
    fn slides_up_from_8px_below() {
        assert_eq!(offset(0.), px(8.));
        assert_eq!(offset(0.5), px(4.));
        assert_eq!(offset(1.), px(0.));
    }
}
