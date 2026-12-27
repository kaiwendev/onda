//! What a camera and a turning light need to know.
use std::f32::consts::PI;

type M4 = [[f32; 4]; 4];

/// A view 90 degrees high.
pub fn projection(aspect: f32) -> M4 {
    [[1. / aspect, 0., 0., 0.], [0., 1., 0., 0.], [0., 0., -1., -1.], [0., 0., -0.2, 0.]]
}
/// The camera above the winding road, which looks where the road goes.
pub fn road_view(t: f32) -> M4 {
    let high = |v: f32| v.sin() * 0.5 + 0.5;
    let x = |p: f32| (PI * p * 4. + t).cos() * 25. + (PI * p * 8. + t * 2.).cos().powi(2) * 5.;
    let y = |p: f32| -high(PI * p * 8. + t) * 10. - high(PI * p + t / 8.).powi(5) * 10.;
    let (a, b) = (0.025, 0.032);
    // Backwards is where the camera does not look.
    let back = unit([(x(a) - x(b)) * 2., (y(a) - y(b)) * 5., 10.]);
    let right = unit([back[2], 0., -back[0]]);
    let up = [back[1] * right[2] - back[2] * right[1], back[2] * right[0] - back[0] * right[2], back[0] * right[1] - back[1] * right[0]];
    let eye = [0., 8., -5.];
    let far = |v: [f32; 3]| -(v[0] * eye[0] + v[1] * eye[1] + v[2] * eye[2]);
    [
        [right[0], up[0], back[0], 0.],
        [right[1], up[1], back[1], 0.],
        [right[2], up[2], back[2], 0.],
        [far(right), far(up), far(back), 1.],
    ]
}
fn unit(v: [f32; 3]) -> [f32; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|c| c / n)
}
/// Only the turn of a view.
pub fn columns3(m: M4) -> [[f32; 4]; 3] {
    [m[0], m[1], m[2]].map(|c| [c[0], c[1], c[2], 0.])
}
/// How far the bursting light has turned about all three axes.
pub fn burst_turn(t: f32) -> M4 {
    let ((sx, cx), (sy, cy), (sz, cz)) = ((t * 0.31).sin_cos(), (t * 0.21).sin_cos(), (t * 0.17).sin_cos());
    let x = [[1., 0., 0.], [0., cx, -sx], [0., sx, cx]];
    let y = [[cy, 0., sy], [0., 1., 0.], [-sy, 0., cy]];
    let z = [[cz, -sz, 0.], [sz, cz, 0.], [0., 0., 1.]];
    let by = |a: [[f32; 3]; 3], b: [[f32; 3]; 3]| b.map(|c| [0, 1, 2].map(|row| a[0][row] * c[0] + a[1][row] * c[1] + a[2][row] * c[2]));
    let [a, b, c] = by(by(z, y), x).map(|c| [c[0], c[1], c[2], 0.]);
    [a, b, c, [0., 0., 0., 1.]]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: &[[f32; 4]], b: &[[f32; 3]]) {
        for (n, (a, b)) in a.iter().zip(b).enumerate() {
            // The place is the turn times the distance of the camera, and so is its rounding.
            let most = if n == 3 { 0.01 } else { 0.002 };
            for (a, b) in a.iter().zip(b) {
                assert!((a - b).abs() < most, "{a} is not {b}")
            }
        }
    }
    /// Taken from the originals while they ran.
    #[test]
    fn cameras_look_where_the_originals_do() {
        near(&road_view(3.5182), &[[0.9681, -0.0302, -0.2487], [0., 0.9927, -0.1207], [0.2506, 0.1169, 0.961], [1.2528, -7.3572, 5.7708]]);
        near(&burst_turn(2.965), &[[0.7112, -0.3924, 0.5833], [0.699, 0.3069, -0.6459], [0.0744, 0.8671, 0.4926]]);
    }
}
