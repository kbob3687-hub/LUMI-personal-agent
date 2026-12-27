//! Shared timing for the light-catching sequence. The gaze target, wrist
//! positions, living spark and return to the tail must all agree.
use crate::motion::{pulse, smooth};

pub const CATCH: f32 = 3.02;
pub const RETURN: f32 = 4.42;
pub const DURATION: f32 = 5.06;
const KEYS: [(f32, f32, f32); 10] = [
    (0., 104., -89.),
    (0.44, 127., -147.),
    (0.96, 33., -192.),
    (1.48, -101., -147.),
    (1.91, -86., -96.),
    (2.28, -115., -119.),
    (2.75, 29., -74.),
    (CATCH, 54., -86.),
    (3.47, 0., -77.),
    (3.70, 0., -80.),
];
/// The flight uses Hermite tangents between keys. It pauses in both paws,
/// then takes a high arch back to the tail. Coordinates are relative to feet.
pub fn light(age: f32, side: f32) -> [f32; 2] {
    let x = age.max(0.);
    if x >= 3.70 {
        let q = smooth((x - 3.70) / (RETURN - 3.70));
        return [
            side * (105. * q),
            -80. - 82. * (std::f32::consts::PI * q).sin() - 13. * q,
        ];
    }
    let index = KEYS
        .partition_point(|v| v.0 <= x)
        .saturating_sub(1)
        .min(KEYS.len() - 2);
    let [a, b, c, d] = [
        KEYS[index.saturating_sub(1)],
        KEYS[index],
        KEYS[index + 1],
        KEYS[(index + 2).min(KEYS.len() - 1)],
    ];
    let u = (x - b.0) / (c.0 - b.0);
    let curve = |w: f32, x: f32, y: f32, z: f32| {
        let slope1 = if index == 0 || index >= 8 {
            0.
        } else {
            0.44 * (y - w)
        };
        let slope2 = if index >= 7 { 0. } else { 0.44 * (z - x) };
        x + (y - x) * smooth(u) + slope1 * u * (1. - u).powi(2) - slope2 * u * u * (1. - u)
    };
    [side * curve(a.1, b.1, c.1, d.1), curve(a.2, b.2, c.2, d.2)]
}
pub fn reach(age: f32, hand: f32, side: f32) -> ([f32; 2], f32) {
    let [x, y] = light(age, side);
    let close = smooth((age - 2.94) / 0.43) * smooth((4.06 - age) / 0.39);
    if hand == side {
        let chase = smooth((age - 2.43) / 0.52) * smooth((3.99 - age) / 0.38);
        (
            [x.clamp(-4., 66.) + hand * (9. + close * 6.), y + 5.],
            chase,
        )
    } else {
        let early = pulse(age, 1.99, 0.53);
        let catch = pulse(age, 3.5, 0.6);
        if early > catch {
            ([x * 0.81, y + 18.], early)
        } else {
            ([hand * 15., -72.], catch.max(close))
        }
    }
}
pub fn caught(age: f32) -> f32 {
    smooth((age - CATCH) / 0.25) * smooth((4.68 - age) / 0.44)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn continuous_mirrored_catch_reaches_the_return_point() {
        let mut prev = light(0., 1.);
        for i in 0..=500 {
            let t = i as f32 / 100.;
            let p = light(t, 1.);
            assert!((prev[0] - p[0]).hypot(prev[1] - p[1]) < 6.);
            assert_eq!(light(t, -1.), [-p[0], p[1]]);
            prev = p;
        }
        let (hand, k) = reach(CATCH, 1., 1.);
        let spark = light(CATCH, 1.);
        assert!(k > 0.9 && (hand[0] - spark[0]).hypot(hand[1] - spark[1]) < 15.);
        assert!((light(RETURN, 1.)[0] - 105.).abs() < 0.1);
    }
}
