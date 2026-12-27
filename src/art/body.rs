use super::*;

fn bean(s: &mut Canvas<'_>, x: f32, y: f32, tilt: f32, sx: f32, sy: f32) {
    s.at(local(x, y, tilt, sx, sy), |s| {
        s.joint(Joint::Toe, [-19., -25., 38., 47.], |s| {
            let paw = path(-15., 0.)
                .q(-15., -21., 0., -21.)
                .q(15., -21., 15., 0.)
                .q(15., 18., 0., 18.)
                .q(-15., 18., -15., 0.)
                .z();
            s.art(
                &paw,
                linear(-4., -20., 2., 18., [0xfff0d1, 0xf6c7ae, 0xb57889]),
                EDGE,
                2.,
            );
            s.fill(
                &oval(0., 0., 12.5, 15.),
                linear(-1., -15., 3., 13., [0xd98e91, 0x955d79]),
            );
            s.fill(
                &oval(0., 5., 6.2, 6.),
                linear(0., 0., 1., 12., [0xffb391, 0xf38179]),
            );
            for i in -1..=1 {
                s.fill(
                    &oval(i as f32 * 6.5, -7. + (i * i) as f32 * 3., 2.52, 3.4),
                    0xffaf91,
                );
            }
        });
    });
}

fn hind(s: &mut Canvas<'_>, p: Pose, side: f32) {
    let moving = p.walk;
    let phase = p.stride + if side > 0. { 0. } else { std::f32::consts::PI };
    let lift = (phase.sin().max(0.) * 18. * moving + 10. * p.air + 3. * p.hang) * (1. - p.lie);
    let x = side * (47. - 26. * moving + 6. * p.air - 10. * p.hang) + p.lie * 35.
        - p.turn * 26.
        - moving * phase.cos() * 19.75 * p.turn;
    let y = -24. - lift;
    s.at(
        local(
            x,
            y,
            side * (6. + 13. * p.hang) + p.velocity * 15. + p.turn * phase.cos() * moving * 12.,
            side * (1. - moving * 0.38),
            1. - p.lie * 0.14,
        ),
        |s| {
            s.joint(Joint::Hip, [-29., -55., 70., 83.], |s| {
                let thigh = path(-22., -36.)
                    .q(2., -58., 19., -32.)
                    .q(18., -36., 17., -38.)
                    .q(28., -35., 27., -20.)
                    .q(31., -23., 31., -25.)
                    .q(37., -8., 29., 1.)
                    .l(31., -2.)
                    .q(28., 19., 4., 20.)
                    .q(-25., 24., -25., -11.)
                    .z();
                s.art(
                    &thigh,
                    linear(
                        23.,
                        -35.,
                        -15.,
                        9.,
                        [0xffe6c6, 0xf2c7b5, 0xc28d93, 0x976984],
                    ),
                    EDGE,
                    2.4,
                );
                s.stroke(&path(23., -24.).q(30., -14., 21., -4.).end(), 0xffefd4, 2.7);
            });
            let turn = crate::motion::smooth((moving - 0.20) / 0.80);
            s.art(
                &oval(1., 10., 11. + 9. * turn, 12.),
                linear(2., -3., 2., 21., [0xd59c99, 0xffedd1]),
                EDGE,
                2.,
            );
            if turn < 0.93 {
                bean(
                    s,
                    -6.,
                    6.,
                    21. - p.hang * 12.,
                    1. - turn,
                    (1. - turn) * (1. - 0.16 * p.lie),
                );
            }
        },
    );
}

fn scarf(s: &mut Canvas<'_>, p: Pose) {
    let swing = (p.t * 2.7).sin() * 4. + p.wind * 16. + p.walk * 6. * p.stride.sin();
    s.at(local(-41., -4., swing, 1., 1.), |s| {
        s.joint(Joint::Knot, [-46., -8., 55., 45.], |s| {
            let leaf = path(0., 0.)
                .c(-15., -7., -23., 12., -41., 6.)
                .q(-25., 26., -2., 9.)
                .q(-17., 17., -12., 32.)
                .q(4., 25., 3., 7.)
                .z();
            s.art(
                &leaf,
                linear(-27., 3., -20., 25., [0x2c6676, 0x56c0aa, 0x7fe2bf]),
                0x383d55,
                2.,
            );
            s.stroke(&path(-29., 11.).q(-13., 10., -5., 4.).end(), 0x9aebca, 1.5);
            s.stroke(&path(-10., 24.).q(-6., 11., 0., 7.).end(), 0x417b85, 1.25);
        });
    });
    s.joint(Joint::Scarf, [-60., -30., 120., 64.], |s| {
        let wrap = path(-52., -25.)
            .c(-36., -7., 27., -10., 50., -24.)
            .q(58., -6., 46., 6.)
            .q(42., 15., 9., 25.)
            .q(0., 29., -8., 24.)
            .q(-46., 11., -48., 3.)
            .q(-55., -5., -52., -25.)
            .z();
        s.art(
            &wrap,
            linear(2., -15., 4., 24., [0x19435a, 0x267c7f, 0x4abda5, 0x8ae4ba]),
            0x33374f,
            2.3,
        );
        s.fill(
            &path(-47., -5.)
                .q(-30., 5., -1., 3.)
                .q(23., 5., 49., -10.)
                .q(46., 6., 3., 14.)
                .q(-30., 6., -37., 8.)
                .z(),
            alpha(0x295676, 0.56),
        );
        s.fill(
            &path(-40., 2.)
                .q(-32., 2., -13., 11.)
                .q(-20., 4., -26., 1.)
                .q(-39., 0., -40., 2.)
                .z(),
            0x72e7bb,
        );
    });
    if let Some(id) = p
        .pin
        .filter(|&n| usize::from(n) < crate::letters::LETTERS.len())
    {
        s.at(local(-42., 8., -8. + swing * 0.56, 1., 1.), |s| {
            s.joint(Joint::Pin(id), [-18., -17., 36., 36.], |s| {
                s.haze(0., 3.5, 15., 12., 0x3c2549, 0.54);
                s.at(local(0., 0., 0., 0.72, 0.72), |s| pin::draw(s, id));
            });
        });
    }
    s.at(local(6. + p.turn * 10., 11., -swing * 0.72, 1., 1.), |s| {
        s.joint(Joint::Bell, [-15., -15., 30., 34.], |s| {
            s.art(&oval(0., -5., 4.6, 5.4), 0xfda737, 0x673542, 1.6);
            let bell = oval(0., 4., 11., 10.8);
            s.art(
                &bell,
                radial(-3., 0., 14., [0xffffbb, 0xffca47, 0xe98124, 0xffcf63]),
                0x6f3542,
                2.,
            );
            s.stroke(&path(-9.5, 5.).q(0., 0., 9.5, 5.).end(), 0xffea86, 1.8);
            s.dot(0., 7., 2.6, 0x713237);
            s.stroke(&path(0., 7.).l(0., 14.).end(), 0x713237, 1.8);
            s.fill(&oval(-3., -1., 3., 1.75), 0xfffed3);
        });
    });
}

pub(super) fn torso(s: &mut Canvas<'_>, p: Pose) {
    for side in [-1., 1.] {
        hind(s, p, side);
    }
    let x = 9. * p.lie + 4. * p.turn;
    let y = -8.
        - p.hang * 16.
        - p.air * 10.
        - p.walk * (3.5 + 3.5 * (p.stride * 2.).cos())
        - p.stretch * 17.;
    let sy = 1. + p.breath * 0.018 - p.lie * 0.48 - p.compression * 0.24 + p.stretch * 0.25;
    let sx = 1. + p.breath * 0.018 + p.lie * 0.23 + p.compression * 0.08;
    s.at(local(x, y, p.wind * 3., sx, sy), |s| {
        s.joint(Joint::Ruff, [-64., -111., 128., 118.], |s| {
            let body = path(-35., -105.)
                .q(-51., -101., -54., -83.)
                .q(-60., -74., -54., -62.)
                .l(-58., -65.)
                .q(-55., -44., -45., -41.)
                .q(-47., -12., -23., -6.)
                .q(0., 2., 24., -6.)
                .q(43., -15., 45., -38.)
                .l(53., -32.)
                .q(54., -42., 50., -57.)
                .l(56., -52.)
                .q(58., -74., 48., -80.)
                .l(54., -79.)
                .q(49., -103., 31., -105.)
                .z();
            s.art(
                &body,
                linear(
                    -8.,
                    -101.,
                    12.,
                    -6.,
                    [0x9c6381, 0xffd9b5, 0xffebd1, 0xdba79d],
                ),
                EDGE,
                2.4,
            );
            let ruff = path(-36., -87.)
                .q(-18., -67., 31., -88.)
                .l(40., -71.)
                .l(36., -73.)
                .q(41., -56., 29., -45.)
                .l(28., -50.)
                .q(24., -40., 13., -36.)
                .l(16., -41.)
                .q(7., -38., 0., -25.)
                .q(-3., -37., -15., -40.)
                .l(-12., -35.)
                .q(-28., -38., -31., -51.)
                .l(-32., -45.)
                .q(-44., -53., -40., -68.)
                .l(-45., -62.)
                .z();
            s.art(
                &ruff,
                linear(7., -73., -3., -27., [0xeab79b, 0xfff4d8, 0xffe8c8]),
                0xe6ac92,
                1.3,
            );
        });
        s.at(
            local(
                11. * p.turn - 10. * p.lie,
                -77. + 6. * p.pitch,
                0.35 * p.head_roll,
                1.,
                1.,
            ),
            |s| scarf(s, p),
        );
    });
}

/// A planted paw swings about the shoulder during stance. During grooming
/// or waving it passes in front of the cheek, revealing the pads.
pub(super) fn paws(s: &mut Canvas<'_>, p: Pose, front: bool) {
    for side in [-1., 1.] {
        let right = side > 0.;
        let salutation = if right { p.wave } else { 0. };
        let groom = if !right { p.wash } else { 0. };
        let (wrist, reach) = crate::ritual::reach(p.chase_age, side, p.tail_side.signum());
        let leap = p.hunt * reach;
        let raised = salutation + groom + leap + p.eat + p.read;
        if (raised > 0.12 || p.lie > 0.56) != front {
            continue;
        }
        let phase = p.stride + if right { std::f32::consts::PI } else { 0. };
        let swing = (p.t * 7.3).sin();
        let walk_offset = -p.walk * phase.cos() * p.turn * 19.75;
        let foot_x = side
            * (13. + p.lie * 14. + p.walk * 9. + p.air * (24. - p.velocity * 9.) + p.hang * 12.)
            + walk_offset
            + p.turn * 30.
            - p.lie * 23.
            - p.stretch * 13.
            + salutation * (56. + swing * 11.)
            - groom * (29. + 6. * swing)
            + side * (p.eat * 8. + p.read * 35.)
            - p.hang * 11. * p.wind;
        let lift = p.walk * phase.sin().max(0.) * 18.
            + p.air * (27. - p.velocity * 15. + side * 7.)
            + p.hang * (2. + side * swing * 2.)
            + salutation * (92. + 4. * swing)
            + groom * (110. + swing * 11.)
            + p.eat * 60.
            + p.read * 31.;
        let foot_x = foot_x + (wrist[0] - foot_x) * leap;
        let foot_y = (-11. - lift) * (1. - leap) + wrist[1] * leap;
        let shoulder_x = side * (26. + p.lie * 5. - p.walk * 6.) + p.turn * 21. - p.lie * 26.;
        let shoulder_y = -56. + p.lie * 28. + p.compression * 10. - p.air * 9. - raised * 6.;
        let dx = foot_x - shoulder_x;
        let dy = foot_y - shoulder_y;
        let len = dx.hypot(dy).max(10.);
        let angle = -dx.atan2(dy).to_degrees();
        let bend = -(salutation * 21. + groom * 24. + leap * 14. + p.eat * 11. + p.read * 6.)
            .min(len * 0.55);
        s.at(local(shoulder_x, shoulder_y, angle, side, 1.), |s| {
            let paw = path(-12., 0.)
                .q(-18. + bend, len * 0.45, -13., len + 2.)
                .c(-10., len + 14., 12., len + 14., 14., len)
                .q(18. + bend, len * 0.55, 14., 0.)
                .q(3., -14., -12., 0.)
                .z();
            s.fill(
                &paw,
                linear(
                    1.,
                    -5.,
                    6.,
                    len + 9.,
                    [0xffe6c8, 0xffead2, 0xdaaaa6, 0xffebca],
                ),
            );
            s.stroke(
                &path(-12., 0.)
                    .q(-18. + bend, len * 0.45, -13., len + 2.)
                    .c(-10., len + 14., 12., len + 14., 14., len)
                    .q(18. + bend, len * 0.55, 14., 0.)
                    .end(),
                EDGE,
                1.8,
            );
            s.stroke(
                &path(14., 0.).q(3., -14., -12., 0.).end(),
                alpha(EDGE, (0.32 + raised).min(1.)),
                1.6,
            );
            s.fill(
                &path(10., 1.)
                    .q(15. + bend * 0.73, len * 0.42, 10. + bend * 0.47, len * 0.62)
                    .q(11. + bend * 0.55, len * 0.33, 6. + bend * 0.4, len * 0.26)
                    .l(9. + bend * 0.4, len * 0.28)
                    .z(),
                alpha(0xfff9d8, 0.81),
            );
            s.fill(
                &path(-11., len)
                    .q(-3., len - 10., 11., len - 4.)
                    .q(9., len + 9., 1., len + 9.)
                    .q(-9., len + 9., -11., len)
                    .z(),
                0xffecd3,
            );
            for v in [-4., 4.] {
                s.stroke(
                    &path(v, len + 3.).q(v + 1., len + 6., v, len + 9.).end(),
                    0xc2837e,
                    1.15,
                );
            }
        });
        if salutation + leap > 0.36 {
            let open = crate::motion::smooth((salutation + leap - 0.35) / 0.48);
            bean(s, foot_x, foot_y, angle, side * 0.89 * open, 0.80 * open);
        }
    }
}
