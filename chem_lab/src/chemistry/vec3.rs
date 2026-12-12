use std::f32::consts::PI;

pub type V3 = [f32; 3];

pub fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn scale(a: V3, s: f32) -> V3 { [ a[0] * s, a[1] * s, a[2] * s ] } 
pub fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn length(a: V3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: V3) -> V3 { scale(a, 1.0 / length(a)) }

pub fn rotate_around(v: V3, axis: V3, angle: f32) -> V3 {
    let (s, c) = angle.sin_cos();
    add(
        add(scale(v, c), scale(cross(axis, v), s)),
        scale(axis, dot(axis, v) * (1.0 - c)),
    )
}

pub fn rotation_aligning(from: V3, to: V3) -> (V3, f32) {
    let from = normalize(from);
    let to = normalize(to);
    let d = dot(from, to).clamp(-1.0, 1.0);
    let axis = cross(from, to);

    if length(axis) < 1e-6 {
        if d > 0.0 {
            return ([1.0, 0.0, 0.0], 0.0);
        }
        let helper = if from[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [ 0.0, 1.0, 0.0] };
        return (normalize(cross(from, helper)), PI);
    }
    (normalize(axis), d.acos())
}