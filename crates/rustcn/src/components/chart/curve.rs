//! The natural cubic spline of d3 `curveNatural`, which Recharts draws for `type="natural"`.

use gpui::{Pixels, Point, point, px};

/// A cubic Bézier segment from the end of the segment before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Cubic {
    pub(super) control_a: Point<Pixels>,
    pub(super) control_b: Point<Pixels>,
    pub(super) to: Point<Pixels>,
}

/// The segments of the natural cubic spline through `points`, which starts at the first point.
/// Two points give one straight segment, fewer give none.
pub(super) fn natural_curve(points: &[Point<Pixels>]) -> Vec<Cubic> {
    if points.len() < 3 {
        return points
            .windows(2)
            .map(|pair| Cubic {
                control_a: pair[0],
                control_b: pair[1],
                to: pair[1],
            })
            .collect();
    }
    let xs: Vec<f64> = points.iter().map(|p| f32::from(p.x) as f64).collect();
    let ys: Vec<f64> = points.iter().map(|p| f32::from(p.y) as f64).collect();
    let (x_a, x_b) = control_points(&xs);
    let (y_a, y_b) = control_points(&ys);
    points[1..]
        .iter()
        .enumerate()
        .map(|(index, to)| Cubic {
            control_a: at(x_a[index], y_a[index]),
            control_b: at(x_b[index], y_b[index]),
            to: *to,
        })
        .collect()
}

/// The point at `x`, `y`.
fn at(x: f64, y: f64) -> Point<Pixels> {
    point(px(x as f32), px(y as f32))
}

/// The first and the second control coordinate of each segment through `x`, like d3
/// `controlPoints`: the tridiagonal system of a spline whose second derivative is 0 at both
/// ends, solved with the Thomas algorithm. `x` has at least three values.
fn control_points(x: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let n = x.len() - 1;
    let mut lower = vec![1.; n];
    let mut diagonal = vec![4.; n];
    let mut rhs: Vec<f64> = (0..n).map(|i| 4. * x[i] + 2. * x[i + 1]).collect();
    (lower[0], diagonal[0], rhs[0]) = (0., 2., x[0] + 2. * x[1]);
    (lower[n - 1], diagonal[n - 1], rhs[n - 1]) = (2., 7., 8. * x[n - 1] + x[n]);
    for i in 1..n {
        let m = lower[i] / diagonal[i - 1];
        diagonal[i] -= m;
        rhs[i] -= m * rhs[i - 1];
    }
    let mut first = vec![0.; n];
    first[n - 1] = rhs[n - 1] / diagonal[n - 1];
    for i in (0..n - 1).rev() {
        first[i] = (rhs[i] - first[i + 1]) / diagonal[i];
    }
    let mut second: Vec<f64> = (0..n - 1).map(|i| 2. * x[i + 1] - first[i + 1]).collect();
    second.push((x[n] + first[n - 1]) / 2.);
    (first, second)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f32, y: f32) -> Point<Pixels> {
        point(px(x), px(y))
    }

    fn assert_near(actual: Point<Pixels>, expected: Point<Pixels>) {
        let distance = (actual.x - expected.x).abs() + (actual.y - expected.y).abs();
        assert!(distance < px(1e-4), "{actual:?} != {expected:?}");
    }

    #[test]
    fn natural_curve_matches_d3_control_points() {
        let curve = natural_curve(&[p(0., 0.), p(1., 1.), p(2., 0.)]);
        assert_eq!(curve.len(), 2);
        assert_near(curve[0].control_a, p(1. / 3., 0.5));
        assert_near(curve[0].control_b, p(2. / 3., 1.));
        assert_eq!(curve[0].to, p(1., 1.));
        assert_near(curve[1].control_a, p(4. / 3., 1.));
        assert_near(curve[1].control_b, p(5. / 3., 0.5));
        assert_eq!(curve[1].to, p(2., 0.));
    }

    #[test]
    fn natural_curve_is_smooth_and_straight_at_its_ends() {
        let points = [p(0., 10.), p(10., 40.), p(20., 0.), p(30., 25.), p(40., 5.)];
        let curve = natural_curve(&points);
        assert_eq!(curve.len(), 4);
        for (before, after) in curve.iter().zip(&curve[1..]) {
            assert_near(before.to - before.control_b, after.control_a - before.to);
        }
        let first = curve[0];
        assert_near(
            points[0] + first.control_b - first.control_a,
            first.control_a,
        );
        let last = curve[3];
        assert_near(last.to + last.control_a - last.control_b, last.control_b);
    }

    #[test]
    fn natural_curve_keeps_collinear_points_on_their_line() {
        let curve = natural_curve(&[p(0., 0.), p(10., 10.), p(20., 20.), p(30., 30.)]);
        for segment in curve {
            assert_near(
                segment.control_a,
                p(segment.control_a.x.into(), segment.control_a.x.into()),
            );
            assert_near(
                segment.control_b,
                p(segment.control_b.x.into(), segment.control_b.x.into()),
            );
        }
    }

    #[test]
    fn natural_curve_of_two_points_is_straight() {
        let curve = natural_curve(&[p(0., 0.), p(10., 5.)]);
        assert_eq!(
            curve,
            vec![Cubic {
                control_a: p(0., 0.),
                control_b: p(10., 5.),
                to: p(10., 5.)
            }]
        );
        assert!(natural_curve(&[p(0., 0.)]).is_empty());
        assert!(natural_curve(&[]).is_empty());
    }
}
