use serde::{Deserialize, Serialize};

/// A smooth function from 0..=1 to 0..=1 through its points, without overshooting them.
///
/// Uses only additions, multiplications and divisions, so it gives the same numbers on every
/// system.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Vec<[f32; 2]>", into = "Vec<[f32; 2]>")]
pub struct Curve(Vec<[f32; 2]>);

/// More points than anyone places by hand.
const MAX_POINTS: usize = 256;

impl Curve {
    /// A curve through these points. They start at x = 0, end at x = 1, go to the right and
    /// stay between 0 and 1.
    pub fn new(points: impl Into<Vec<[f32; 2]>>) -> Option<Self> {
        let points = points.into();
        let inside = |v: f32| (0. ..=1.).contains(&v);
        let fits = (2..=MAX_POINTS).contains(&points.len())
            && points[0][0] == 0.
            && points[points.len() - 1][0] == 1.
            && points.iter().all(|p| inside(p[1]))
            && points.windows(2).all(|p| p[0][0] < p[1][0]);
        fits.then_some(Self(points))
    }
    /// The same value everywhere.
    pub fn flat(value: f32) -> Self {
        let value = value.clamp(0., 1.);
        Self(vec![[0., value], [1., value]])
    }
    /// The points, from left to right.
    pub fn points(&self) -> &[[f32; 2]] {
        &self.0
    }
    /// The value at `x`, or at the nearest end.
    pub fn at(&self, x: f32) -> f32 {
        let p = &self.0;
        let after = p.partition_point(|p| p[0] <= x);
        if after == 0 || x.is_nan() {
            return p[0][1];
        }
        if after == p.len() {
            return p[after - 1][1];
        }
        let i = after - 1;
        let ([ax, ay], [bx, by]) = (p[i], p[i + 1]);
        let width = bx - ax;
        let t = (x - ax) / width;
        let u = 1. - t;
        let (ma, mb) = (self.slope(i) * width, self.slope(i + 1) * width);
        let y = ay * u * u * (1. + 2. * t) + ma * t * u * u + by * t * t * (3. - 2. * t)
            - mb * t * t * u;
        y.clamp(ay.min(by), ay.max(by))
    }
    /// The slope at a point: that of the flatter neighbour, and none at a peak.
    fn slope(&self, i: usize) -> f32 {
        let p = &self.0;
        let part = |i: usize| (p[i + 1][1] - p[i][1]) / (p[i + 1][0] - p[i][0]);
        let (left, right) = (part(i.saturating_sub(1)), part(i.min(p.len() - 2)));
        if left * right <= 0. {
            0.
        } else if left.abs() < right.abs() {
            left
        } else {
            right
        }
    }
}
impl TryFrom<Vec<[f32; 2]>> for Curve {
    type Error = &'static str;
    fn try_from(points: Vec<[f32; 2]>) -> Result<Self, Self::Error> {
        Self::new(points).ok_or("a curve goes from x = 0 to x = 1 with values from 0 to 1")
    }
}
impl From<Curve> for Vec<[f32; 2]> {
    fn from(curve: Curve) -> Self {
        curve.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_through_its_points_and_stays_between_them() {
        let points = [[0., 0.2], [0.3, 0.9], [0.5, 0.9], [1., 0.]];
        let curve = Curve::new(points).unwrap();
        for [x, y] in points {
            assert!((curve.at(x) - y).abs() < 1e-6, "{x}");
        }
        for i in 0..=1000 {
            let x = i as f32 / 1000.;
            let y = curve.at(x);
            assert!((0. ..=0.9).contains(&y), "{x}: {y}");
            if (0.3..=0.5).contains(&x) {
                assert_eq!(y, 0.9);
            }
        }
        assert_eq!(curve.at(-1.), 0.2);
        assert_eq!(curve.at(2.), 0.);
        assert_eq!(Curve::flat(0.5).at(0.7), 0.5);
    }

    #[test]
    fn refuses_what_is_no_function() {
        assert!(Curve::new([[0., 0.]]).is_none());
        assert!(Curve::new([[0., 0.], [0.5, 1.]]).is_none());
        assert!(Curve::new([[0., 0.], [0., 1.], [1., 1.]]).is_none());
        assert!(Curve::new([[0., 0.], [1., f32::NAN]]).is_none());
        assert!(Curve::new([[0., 0.], [1., 2.]]).is_none());
    }
}
