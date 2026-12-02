//! The endless pulse of a [`Skeleton`](super::Skeleton), like Tailwind's `animate-pulse`.

use std::time::Duration;

use gpui::{Animation, AnimationElement, AnimationExt, Div, ElementId, Styled, ease_in_out};

/// One pulse, like `animate-pulse`: `pulse 2s cubic-bezier(0.4, 0, 0.6, 1) infinite`.
const PERIOD: Duration = Duration::from_secs(2);

/// A linear animation of one [`PERIOD`] that starts again when it ends. The easing is in
/// [`opacity`].
fn animation() -> Animation {
    Animation::new(PERIOD).repeat()
}

/// The opacity after `delta` (0 to 1) of a pulse: from 1 down to 0.5 at the middle and back
/// to 1, eased on each half like the keyframes of `animate-pulse`.
fn opacity(delta: f32) -> f32 {
    if delta <= 0.5 {
        1.0 - 0.5 * ease_in_out(delta * 2.0)
    } else {
        0.5 + 0.5 * ease_in_out((delta - 0.5) * 2.0)
    }
}

/// Pulses the opacity of `root` forever.
pub(super) fn pulse(root: Div, id: ElementId) -> AnimationElement<Div> {
    root.with_animation(id, animation(), |root, delta| root.opacity(opacity(delta)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulse_lasts_two_seconds_and_repeats() {
        let animation = animation();
        assert_eq!(animation.duration, Duration::from_secs(2));
        assert!(!animation.oneshot);
        assert_eq!((animation.easing)(0.25), 0.25);
    }

    #[test]
    fn opacity_dims_to_half_at_the_midpoint() {
        assert_eq!(opacity(0.), 1.);
        assert_eq!(opacity(0.25), 0.75);
        assert_eq!(opacity(0.5), 0.5);
        assert_eq!(opacity(0.75), 0.75);
        assert_eq!(opacity(1.), 1.);
    }
}
