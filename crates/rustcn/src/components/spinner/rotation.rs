//! The endless turn of a [`Spinner`](super::Spinner), like Tailwind's `animate-spin`.

use std::{f32::consts::TAU, time::Duration};

use gpui::{
    Animation, AnimationElement, AnimationExt, ElementId, Radians, Svg, Transformation, radians,
};

/// One full turn, like `animate-spin`: `spin 1s linear infinite`.
const TURN: Duration = Duration::from_secs(1);

/// A linear animation of one [`TURN`] that starts again when it ends.
fn animation() -> Animation {
    Animation::new(TURN).repeat()
}

/// The angle after `delta` (0 to 1) of a turn: 0 to 2π, clockwise.
fn angle(delta: f32) -> Radians {
    radians(delta * TAU)
}

/// Turns `icon` forever around its center.
pub(super) fn spin(icon: Svg, id: ElementId) -> AnimationElement<Svg> {
    icon.with_animation(id, animation(), |icon, delta| {
        icon.with_transformation(Transformation::rotate(angle(delta)))
    })
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, PI};

    use super::*;

    #[test]
    fn one_turn_takes_a_second_and_repeats() {
        let animation = animation();
        assert_eq!(animation.duration, Duration::from_secs(1));
        assert!(!animation.oneshot);
        assert_eq!((animation.easing)(0.25), 0.25);
    }

    #[test]
    fn angle_is_the_share_of_a_full_turn() {
        assert_eq!(angle(0.).0, 0.);
        assert_eq!(angle(0.25).0, FRAC_PI_2);
        assert_eq!(angle(0.5).0, PI);
        assert_eq!(angle(1.).0, TAU);
    }
}
