//! Twelve small, printed illustrations for the letters. These use the same
//! rig as the pet. The drawing is clipped to its own postcard-sized surface.
use super::*;
use crate::{
    letters::LETTERS,
    motion::{Act, Animator, Signal},
};

pub const W: f32 = 246.;
pub const H: f32 = 308.;

// Zenith, horizon, distant ridge, hills, ink, foreground wash, sunlight.
const PALETTES: [[Hue; 7]; 12] = [
    [
        0x313566, 0xf4aa91, 0x8b78a4, 0x5b527c, 0x302f58, 0x6b6392, 0xffd079,
    ],
    [
        0x77bfc7, 0xffedb4, 0x90ba9c, 0x5d9b86, 0x2b615f, 0xb7cf88, 0xffef9b,
    ],
    [
        0x51668e, 0xd4e5ed, 0x91aabe, 0x557f91, 0x284b68, 0x7ba3b2, 0xbfeaf8,
    ],
    [
        0xee937d, 0xffecab, 0xc98a84, 0x936788, 0x513865, 0xc8888b, 0xffe7a9,
    ],
    [
        0xd7a6c2, 0xffddca, 0xc892a5, 0x926889, 0x623f64, 0xefafb3, 0xffdfc9,
    ],
    [
        0x162252, 0x669eac, 0x3d7192, 0x29536c, 0x142b49, 0x3d7e74, 0xffeb6d,
    ],
    [
        0x399dc0, 0xb4f1ea, 0x86b5c7, 0x4985a4, 0x30566d, 0xf4d69d, 0xfff4c6,
    ],
    [
        0x577aba, 0xf7c99b, 0x9b93bd, 0x5e6299, 0x373c6e, 0xa8a1c2, 0xffe9c6,
    ],
    [
        0xc66a5d, 0xffdc8c, 0xd48969, 0x9f5455, 0x61354c, 0xdd8947, 0xffcf54,
    ],
    [
        0x101c49, 0x8375ad, 0x4c4987, 0x2e3569, 0x171e43, 0x535189, 0xffda9d,
    ],
    [
        0x6285be, 0xefddec, 0x8b9ec2, 0x6278a3, 0x344972, 0xe6effc, 0xffc99a,
    ],
    [
        0x191b4b, 0xc2759b, 0x604882, 0x342e64, 0x1e1a41, 0x66518c, 0xffce75,
    ],
];
fn flutter(s: &mut Canvas<'_>, x: f32, y: f32, h: f32, shade: Hue) {
    s.at(local(x, y, h * 17., h, h), |s| {
        s.stroke(
            &path(-8., -2.).q(-3., -2., 0., 2.).q(2., -3., 9., -4.).end(),
            shade,
            1.6,
        );
    });
}
fn sky(s: &mut Canvas<'_>, n: usize, colors: [Hue; 7]) {
    let [top, horizon, _, _, ink, _, light] = colors;
    s.fill(
        &round(0., 0., W, H, 0.),
        linear(0., 0., 0., 159., [top, mix(top, horizon, 0.45), horizon]),
    );
    let night = matches!(n, 0 | 5 | 9 | 11);
    let x = if matches!(n, 0 | 1 | 4 | 7 | 9 | 11) {
        182.
    } else {
        63.
    };
    let y = if n == 3 { 105. } else { 55. };
    if night {
        for i in 0..96 {
            let xx = ((i * 101 + 12 * n) % 247) as f32;
            let yy = ((i * 83 + n * 17 + i / 8 * 17) % 132) as f32;
            if (xx - x).hypot(yy - y) < 28. {
                continue;
            }
            if i % 19 == 0 {
                s.haze(xx, yy, 10., 10., light, 0.48);
                s.fill(&star(xx, yy, 3., 4.), 0xfff5de);
            } else {
                s.dot(
                    xx,
                    yy,
                    0.4 + (i % 6) as f32 * 0.16,
                    alpha(0xfff2d4, 0.34 + (i % 5) as f32 * 0.13),
                );
            }
        }
        if n == 11 {
            // The fur in letter one has become a filament of stars.
            for i in 0..178 {
                let u = i as f32 / 177.;
                let x = 117. * u + 5. * (i as f32 * 11.).cos();
                let y = 94. - 109. * u
                    + (u * 8.).sin() * 17.
                    + (i as f32 * 1.81).sin() * (3. + (i % 7) as f32);
                if i % 7 == 0 {
                    s.haze(x, y, 25., 17., 0x9288ff, 0.15);
                }
                s.dot(
                    x,
                    y,
                    0.39 + (i % 5) as f32 * 0.14,
                    alpha(0xf8eaff, 0.35 + (i % 6) as f32 * 0.09),
                );
            }
            for (x, y) in [(42., 71.), (109., 32.), (69., 102.)] {
                s.fill(
                    &path(x, y).l(x + 79., y - 42.).l(x + 1., y + 2.).z(),
                    linear(x, y, x + 79., y - 42., [0xffe9b8, alpha(0xfff6ee, 0.01)]),
                );
                s.fill(&star(x, y, 4., 5.), 0xfffcdd);
            }
        }
    }
    s.haze(x, y, 74., 74., light, 0.5);
    if night && n != 5 {
        s.at(local(x, y, -7., 1., 1.), |s| {
            s.fill(
                &path(6., -25.)
                    .c(-26., -26., -34., 12., -8., 23.)
                    .q(15., 31., 26., 6.)
                    .c(0., 20., -15., -7., 6., -25.)
                    .z(),
                linear(0., -25., 0., 25., [0xfffcdc, light]),
            );
        });
    } else if !matches!(n, 2 | 5 | 10) {
        s.dot(
            x,
            y,
            if n == 3 { 37. } else { 21. },
            linear(x, y - 30., x, y + 28., [0xfffdea, light]),
        );
    }
    if !matches!(n, 5 | 11) {
        for (j, (xx, yy, r)) in [
            (-24., 46., 0.8),
            (90., 82., 1.3),
            (185., 53., 0.91),
            (-10., 110., 1.2),
        ]
        .into_iter()
        .enumerate()
        {
            s.at(local(xx, yy, 0., r, r), |s| {
                s.fill(
                    &path(0., 1.)
                        .q(7., -3., 23., -4.)
                        .c(28., -14., 53., -16., 59., -6.)
                        .q(78., -9., 86., -2.)
                        .q(103., -1., 111., 2.)
                        .q(62., 6., 0., 1.)
                        .z(),
                    alpha(0xfff2dc, if night { 0.13 } else { 0.2 + 0.055 * j as f32 }),
                );
            });
        }
    }
    if matches!(n, 1 | 3 | 6 | 7 | 8) {
        for (xx, yy, r) in [(110., 65., 0.8), (129., 48., 0.56), (144., 60., 0.42)] {
            flutter(s, xx, yy, r, alpha(ink, 0.75));
        }
    }
}
fn cottage(s: &mut Canvas<'_>, x: f32, y: f32, size: f32, colors: [Hue; 7], snow: bool) {
    let [_, _, _, wall, ink, _, light] = colors;
    s.at(local(x, y, 0., size, size), |s| {
        s.fill(&round(-15., -43., 7., 20., 0.), ink);
        s.fill(
            &path(-21., 0.)
                .l(-21., -24.)
                .l(0., -40.)
                .l(21., -24.)
                .l(21., 0.)
                .z(),
            linear(0., -38., 0., 0., [wall, ink]),
        );
        s.fill(
            &path(-28., -19.)
                .l(-2., -45.)
                .l(1., -45.)
                .l(29., -19.)
                .l(21., -19.)
                .l(0., -36.)
                .l(-21., -19.)
                .z(),
            ink,
        );
        if snow {
            s.stroke(
                &path(-27., -23.).l(0., -46.).l(28., -22.).end(),
                0xf9f6ff,
                4.5,
            );
        }
        for (xx, yy) in [(-12., -13.), (11., -13.)] {
            s.haze(xx, yy, 13., 13., light, 0.53);
            s.fill(&round(xx - 3.5, yy - 4., 7., 9., 1.), 0xffdf95);
            s.stroke(&path(xx, yy - 4.).l(xx, yy + 5.).end(), ink, 0.87);
            s.stroke(&path(xx - 4., yy).l(xx + 4., yy).end(), ink, 0.87);
        }
        s.fill(&round(-3., -9., 6., 10., 1.), ink);
    });
}
fn distance(s: &mut Canvas<'_>, n: usize, colors: [Hue; 7]) {
    let [_, horizon, far, mid, ink, _, light] = colors;
    let lake = matches!(n, 2 | 3 | 6 | 9);
    let level = if lake { 137. } else { 155. };
    for (k, c) in [far, mid].into_iter().enumerate() {
        s.at(local(0., level + 22. * k as f32, 0., 1., 1.), |s| {
            let mut ridge = path(-8., 74.);
            let mut xx = -8.;
            for i in 0..=10 {
                let yy = 9. * (i as f32 * 1.2 + n as f32 * 3.).sin()
                    - ((n * 7 + i * 13 + k * 21) % 36) as f32;
                ridge = ridge.l(xx, yy);
                xx += 28.;
            }
            s.fill(
                &ridge.l(260., 200.).l(-8., 200.).z(),
                linear(0., -38., 0., 90., [c, mix(c, horizon, 0.45)]),
            );
        });
    }
    if lake {
        s.fill(
            &round(0., 142., W, H - 142., 0.),
            linear(0., 138., 0., 270., [mix(horizon, mid, 0.35), mid, ink]),
        );
        for i in 0..92 {
            let xx = (i * 89 % 250) as f32;
            let yy = 145. + (i * 23 % 86) as f32;
            let glint = (xx - if n == 9 { 177. } else { 54. }).abs() < 20. + (yy - 145.) * 0.18;
            s.stroke(
                &path(xx, yy).l(xx + 4. + (i * 97 % 16) as f32, yy).end(),
                if glint {
                    alpha(0xfff4da, 0.59)
                } else {
                    alpha(light, 0.2)
                },
                1.3,
            );
        }
        if n == 3 {
            s.at(local(31., 166., -6., 0.79, 0.79), |s| pin::draw(s, 3));
            s.stroke(
                &path(11., 178.).q(34., 175., 54., 177.).end(),
                0xffe1aa,
                1.4,
            );
        }
    } else {
        for i in 0..24 {
            let x = ((i * 79 + n * 17) % 261) as f32;
            let h = 17. + ((i * 53 + n * 17) % 39) as f32;
            crate::sky::pine(s, x, 194. + (x / 46.).cos() * 9., h, mix(ink, mid, 0.5));
        }
    }
    if matches!(n, 0 | 7 | 10 | 11) {
        cottage(s, 34., 165., 1.11, colors, n == 10);
    }
    if n == 6 {
        s.fill(
            &path(184., 143.)
                .l(205., 123.)
                .l(238., 116.)
                .l(258., 110.)
                .l(258., 143.)
                .z(),
            ink,
        );
        s.art(
            &path(210., 130.).l(215., 84.).l(224., 84.).l(229., 130.).z(),
            0xffede0,
            ink,
            1.2,
        );
        s.fill(
            &path(212., 106.)
                .l(226., 100.)
                .l(227., 109.)
                .l(211., 115.)
                .z(),
            0xcc5654,
        );
        s.art(&round(213., 78., 13., 11., 1.), 0xffdf95, ink, 2.);
        s.fill(&path(209., 79.).l(219., 69.).l(230., 79.).z(), ink);
    }
}
fn bough(s: &mut Canvas<'_>, n: usize, ink: Hue) {
    let pink = n == 4;
    s.stroke(&path(-5., 5.).q(12., 46., 72., 59.).end(), ink, 5.);
    for (i, (x, y, dx, dy)) in [
        (11., 25., 40., 0.),
        (26., 43., 28., 70.),
        (48., 51., 73., 32.),
        (60., 56., 76., 80.),
        (8., 17., 50., 20.),
        (47., 53., 44., 82.),
        (63., 55., 95., 55.),
    ]
    .into_iter()
    .enumerate()
    {
        s.stroke(&path(x, y).q(dx, (y + dy) * 0.5, dx, dy).end(), ink, 2.);
        s.at(local(dx, dy, i as f32 * 41., 0.53, 0.53), |s| {
            if n == 1 {
                s.art(
                    &path(-3., 16.)
                        .q(-19., -3., 7., -19.)
                        .q(17., 7., -3., 16.)
                        .z(),
                    linear(0., -15., 2., 15., [0xdaf499, 0x52a967]),
                    ink,
                    1.5,
                );
            } else {
                pin::draw(s, if pink { 4 } else { 8 });
            }
        });
    }
}
fn ground(s: &mut Canvas<'_>, n: usize, colors: [Hue; 7]) {
    let [_, _, _, mid, ink, ground, light] = colors;
    if n != 6 {
        for (j, x) in [0., 21., 222., 245.].into_iter().enumerate() {
            crate::sky::pine(s, x, 253., [125., 53., 47., 107.][j], ink);
        }
    }
    s.fill(
        &path(-1., 195.)
            .q(95., 260., 247., 205.)
            .l(247., 310.)
            .l(-1., 310.)
            .z(),
        linear(0., 211., 0., 308., [ground, mix(ground, mid, 0.59)]),
    );
    if n == 10 {
        s.fill(
            &path(-1., 241.)
                .q(153., 219., 248., 256.)
                .l(248., 312.)
                .l(-1., 312.)
                .z(),
            linear(0., 229., 0., 311., [0xfbfaff, 0xbbccec]),
        );
    }
    for i in 0..46 {
        let x = ((i * 93 + n * 29) % 253) as f32;
        let y = 232. + ((i * 43 + n * 27) % 74) as f32;
        s.fill(
            &oval(x, y, 1.5 + (i % 9) as f32, 0.95),
            alpha(if i % 2 == 0 { ink } else { light }, 0.27),
        );
    }
}
fn details(s: &mut Canvas<'_>, n: usize, colors: [Hue; 7]) {
    let [_, _, _, mid, ink, _, light] = colors;
    if matches!(n, 1 | 4 | 8) {
        bough(s, n, ink);
    }
    if n == 2 || n == 10 {
        for i in 0..97 {
            let x = ((i * 193 + n) % 249) as f32;
            let y = ((i * 89 + 13 * i / 5) % 302) as f32;
            if (42.0..200.).contains(&x) && (96.0..255.).contains(&y) {
                continue;
            }
            if n == 2 {
                s.stroke(
                    &path(x, y).l(x - 4., y + 10. + (i % 8) as f32).end(),
                    alpha(0xcdf6ff, 0.4),
                    1.1,
                );
            } else {
                s.dot(x, y, 0.5 + (i % 4) as f32 * 0.46, 0xf3faff);
            }
        }
    }
    if matches!(n, 3 | 6) {
        for i in 0..4 {
            s.at(
                local(
                    22. + i as f32 * 73.,
                    286. + (i % 2) as f32 * 10.,
                    -17. + i as f32 * 13.,
                    0.43,
                    0.43,
                ),
                |s| pin::draw(s, 6),
            );
        }
        return;
    }
    if n == 7 {
        for (x, y, r) in [(60., 67., -22.), (21., 99., -80.), (212., 98., 22.)] {
            s.at(local(x, y, r, 0.61, 0.61), |s| pin::draw(s, 7));
        }
    }
    if matches!(n, 4 | 8) {
        for (i, (x, y)) in [
            (28., 91.),
            (109., 81.),
            (61., 104.),
            (222., 119.),
            (168., 284.),
            (93., 293.),
            (56., 273.),
        ]
        .into_iter()
        .enumerate()
        {
            let angle = i as f32 * 71. - 14.;
            s.at(local(x, y, angle, 0.9, 0.9), |s| {
                if n == 4 {
                    s.fill(
                        &path(0., 6.)
                            .c(-4., 4., -6., -6., -1., -6.)
                            .l(0., -3.)
                            .l(2., -6.)
                            .c(7., -4., 4., 4., 0., 6.)
                            .z(),
                        linear(0., -6., 2., 6., [0xfff1df, 0xffad9d]),
                    );
                } else {
                    s.at(local(0., 0., 0., 0.36, 0.36), |s| pin::draw(s, 8));
                }
            });
        }
    }
    if n == 10 {
        // Two sets of paw prints turning home, one going each way.
        for d in [-1., 1.] {
            for i in 0..6 {
                let x = 68. + 19. * i as f32;
                let y = 280. + d * 8. + 2.3 * (i as f32 * 3.1).cos() + ((x - 73.) / 38.).sin() * 9.;
                s.at(local(x, y, 94. * d + 10., 0.85, 0.78), |s| {
                    s.fill(&oval(0., 2., 3.9, 3.), alpha(0x6e78a7, 0.52));
                    for (xx, yy) in [(-4., -1.6), (-1.5, -4.), (1.5, -4.), (4., -1.6)] {
                        s.fill(&oval(xx, yy, 1.26, 1.55), alpha(0x6e78a7, 0.56));
                    }
                });
            }
        }
    }
    for side in [-1., 1.] {
        s.at(
            local(if side > 0. { 0. } else { W }, H, 0., side, 1.),
            |s| {
                for i in 0..23 {
                    let x = (i * 29 % 106) as f32;
                    let h = (99. - x * 0.76) * (0.29 + (i * 73 % 50) as f32 / 86.);
                    let tx = x + ((i % 5) as f32 - 2.) * 8.;
                    let stem = path(x, 1.)
                        .q(x, -h * 0.52, tx, -h)
                        .q(x - 12., -h * 0.6, x - 5., 1.)
                        .z();
                    s.fill(&stem, linear(x, -h, x, 0., [mix(mid, ink, 0.32), ink]));
                    if i % 3 == 0 {
                        s.dot(tx, -h, 2.2, if n == 10 { 0xfaf7ff } else { light });
                        s.dot(tx + 2., -h + 2., 1.3, 0xfffbdb);
                    }
                }
            },
        );
    }
    if matches!(n, 0 | 5 | 9 | 11) {
        for i in 0..if n == 5 { 32 } else { 14 } {
            let x = ((i * 71 + 8 * n) % 246) as f32;
            let y = 151. + ((i * 59 + 19 * n) % 151) as f32;
            if (42.0..199.).contains(&x) && y < 277. {
                continue;
            }
            let r = 1.2 + (i % 4) as f32 * 0.34;
            s.haze(x, y, r * 5., r * 5., light, 0.65);
            s.dot(x, y, r, 0xffefb9);
        }
    }
}

pub fn illustration(index: usize, scale: f32, revealed: bool) -> Pixmap {
    let n = index.min(LETTERS.len() - 1);
    let c = PALETTES[n];
    let scale = scale.clamp(0.5, 4.);
    let mut img = Pixmap::new((W * scale).round() as u32, (H * scale).round() as u32).unwrap();
    let mut s = Canvas::new(&mut img, scale);
    sky(&mut s, n, c);
    distance(&mut s, n, c);
    ground(&mut s, n, c);
    if revealed {
        let act = LETTERS[n].pose;
        let mut rig = Animator::new(29 + n as u32);
        let mut pose = Pose::default();
        let t = match act {
            Act::Hunt => 2.38,
            Act::Sleep => 3.95,
            Act::Wash => 1.05,
            Act::Wave => 0.95,
            _ => 1.52,
        };
        for j in 1..=27 {
            let age = t * j as f32 / 27.;
            pose = rig.frame(
                Signal {
                    act,
                    time: age + 1.5,
                    age,
                    pin: Some(n as u8),
                    stars: (n / 2).min(5) as u8,
                    vx: if act == Act::Walk { -120. } else { 0. },
                    ..Default::default()
                },
                t / 27.,
            );
        }
        super::draw(&mut s, pose, 108., 266., 0.554);
    } else {
        s.fill(&round(0., 0., W, H, 0.), alpha(0x26243f, 0.25));
        s.at(local(123., 157., -9., 1., 1.), |s| {
            s.fill(&round(-68., -43., 144., 102., 7.), alpha(c[4], 0.36));
            s.art(&round(-72., -50., 144., 100., 6.), 0xffe2b9, 0x91636a, 2.);
            for d in [-1., 1.] {
                s.stroke(&path(-69. * d, 46.).l(0., -2.).end(), 0xc39075, 1.4);
            }
            s.art(
                &path(-71., -46.)
                    .l(-69., -50.)
                    .l(68., -50.)
                    .q(77., -48., 67., -41.)
                    .l(5., 10.)
                    .q(1., 14., -7., 8.)
                    .z(),
                linear(0., -50., 0., 9., [0xfff9e4, 0xffedc6]),
                0xba896e,
                1.8,
            );
            s.art(&oval(0., 8., 19., 19.), 0xb45365, 0x8a4254, 2.);
            s.stroke(&oval(0., 8., 15., 15.), 0xe5867e, 1.);
            s.fill(&star(0., 8., 9., 12.), 0xffde95);
        });
    }
    details(&mut s, n, c);
    img
}
