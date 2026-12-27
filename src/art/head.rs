use super::*;

/// Ear coordinates start at the root, the tip leans out at rest. The rear
/// contour remains behind the cranial volume when the ear folds down.
fn ear(s: &mut Canvas<'_>, p: Pose, i: usize) {
    let side = i as f32 * 2. - 1.;
    let out = p.ears[i] * side;
    let depth = 1. - 0.10 * (side * p.turn).max(0.);
    s.at(
        local(
            side * 48.,
            -32. + 3. * side * p.turn,
            out,
            side * depth,
            depth,
        ),
        |s| {
            s.joint(Joint::Ear, [-43., -94., 101., 137.], |s| {
                let rim = path(-38., -9.)
                    .c(-29., -39., 4., -87., 18., -88.)
                    .c(34., -90., 47., -34., 45., -12.)
                    .q(48., -17., 49., -19.)
                    .q(52., -6., 46., 4.)
                    .q(49., 3., 52., -2.)
                    .q(52., 12., 43., 20.)
                    .q(46., 20., 49., 17.)
                    .q(47., 31., 27., 37.)
                    .l(-18., 24.)
                    .z();
                s.art(
                    &rim,
                    linear(9., -87., 23., 36., [0x363052, 0x40366a, 0x494074, 0x926f91]),
                    INK,
                    2.8,
                );
                s.fill(
                    &path(-33., -16.)
                        .q(-15., -59., 11., -80.)
                        .q(22., -90., 30., -70.)
                        .q(24., -79., 19., -78.)
                        .q(1., -71., -6., -51.)
                        .l(-5., -59.)
                        .q(-20., -40., -23., -22.)
                        .l(-22., -31.)
                        .z(),
                    linear(10., -86., 1., -22., [0xffd78a, 0x96728b, 0x574771]),
                );
                s.stroke(&path(39., -38.).q(50., 3., 32., 17.).end(), 0x61517d, 2.2);
                let inner = path(-19., -15.)
                    .q(-2., -56., 16., -70.)
                    .c(27., -78., 42., -23., 35., 1.)
                    .q(33., 18., 23., 25.)
                    .l(-16., 14.)
                    .z();
                s.art(
                    &inner,
                    linear(
                        26.,
                        -68.,
                        13.,
                        14.,
                        [0xb95567, 0xfd8f7c, 0xffbc8e, 0xffdbad],
                    ),
                    0x533755,
                    1.55,
                );
                s.fill(
                    &path(18., -70.)
                        .q(33., -62., 35., -20.)
                        .q(27., -61., 14., -63.)
                        .q(2., -51., -4., -42.)
                        .q(8., -64., 18., -70.)
                        .z(),
                    alpha(0xad475c, 0.56),
                );
                let tuft = path(-23., -7.)
                    .q(0., -14., 4., -36.)
                    .q(6., -33., 6., -29.)
                    .q(14., -34., 19., -31.)
                    .l(14., -26.)
                    .q(23., -27., 27., -20.)
                    .l(22., -21.)
                    .q(34., -15., 33., -4.)
                    .q(29., -9., 24., -8.)
                    .q(34., -4., 31., 9.)
                    .q(29., 5., 25., 4.)
                    .q(31., 15., 23., 25.)
                    .l(-24., 18.)
                    .z();
                s.art(
                    &tuft,
                    linear(11., -34., 0., 19., [0xfff9da, 0xffe4bf, 0xe8bba9, 0xb58394]),
                    0xbd8082,
                    1.,
                );
                s.fill(
                    &path(-7., -15.)
                        .q(11., -15., 16., -24.)
                        .l(14., -18.)
                        .q(24., -18., 28., -10.)
                        .q(15., -14., 6., -6.)
                        .q(18., -9., 22., -2.)
                        .q(4., -8., -2., 5.)
                        .z(),
                    0xfff3d5,
                );
            });
        },
    );
}

fn cheek_fur(s: &mut Canvas<'_>, side: f32) {
    s.at(local(0., 0., 0., side, 1.), |s| {
        s.fill(
            &path(68., -13.)
                .q(71., 8., 90., 13.)
                .q(83., 17., 71., 14.)
                .q(73., 20., 84., 27.)
                .q(73., 28., 65., 24.)
                .q(71., 30., 65., 37.)
                .q(66., 27., 54., 28.)
                .q(68., 17., 68., -13.)
                .z(),
            linear(73., 1., 60., 38., [0xffedc7, 0xffdcba, 0xedb7a4]),
        );
        s.fill(
            &path(61., 5.)
                .q(10. + 61., 17., 77., 15.)
                .q(68., 19., 61., 14.)
                .q(69., 25., 65., 26.)
                .q(61., 20., 52., 17.)
                .z(),
            alpha(0xfff8df, 0.84),
        );
    });
}

fn fringe(s: &mut Canvas<'_>, p: Pose) {
    s.at(
        local(
            -2. + p.turn * 10.,
            -49. + p.pitch * 7.,
            -p.wind * 6.,
            1.,
            1.,
        ),
        |s| {
            s.fill(
                &path(-35., 14.)
                    .q(-39., -5., -9., -8.)
                    .q(18., -13., 37., 5.)
                    .q(29., 5., 29., 16.)
                    .l(16., 12.)
                    .q(19., 20., 13., 26.)
                    .q(-1., 27., -10., 15.)
                    .l(-23., 20.)
                    .l(-28., 9.)
                    .z(),
                alpha(0xbc7e78, 0.18),
            );
            s.joint(Joint::Bangs, [-44., -21., 91., 55.], |s| {
                let hair = path(-37., 8.)
                    .q(-33., -10., -8., -10.)
                    .q(-4., -16., 5., -17.)
                    .l(3., -12.)
                    .q(13., -16., 24., -10.)
                    .l(18., -10.)
                    .q(35., -9., 40., 6.)
                    .q(36., 3., 34., 3.)
                    .q(36., 11., 30., 15.)
                    .q(19., 12., 12., 4.)
                    .q(17., 14., 14., 25.)
                    .q(-6., 25., -14., 10.)
                    .q(-20., 14., -22., 19.)
                    .q(-32., 15., -31., 3.)
                    .q(-35., 5., -37., 8.)
                    .z();
                s.art(
                    &hair,
                    linear(0., -13., 0., 22., [0xfff7d1, 0xfff4dc, 0xffdbb6]),
                    0xd99475,
                    1.28,
                );
                s.fill(
                    &path(-30., 6.)
                        .q(-26., -7., -9., -8.)
                        .q(-20., -4., -24., 8.)
                        .l(-23., 3.)
                        .q(-28., 7., -25., 14.)
                        .q(-30., 11., -30., 6.)
                        .z(),
                    0xffffef,
                );
                s.fill(
                    &path(-9., -7.)
                        .q(1., -14., 12., -8.)
                        .q(22., -9., 29., -3.)
                        .q(19., -6., 14., -5.)
                        .q(26., 1., 29., 10.)
                        .q(12., -1., 8., -3.)
                        .q(18., 12., 12., 19.)
                        .q(4., -2., -9., -7.)
                        .z(),
                    0xffffe9,
                );
                s.fill(
                    &path(-13., 4.)
                        .q(-15., 14., 3., 21.)
                        .q(-4., 18., -6., 11.)
                        .q(-1., 15., 2., 15.)
                        .q(-12., 1., -4., -7.)
                        .q(-11., -3., -13., 4.)
                        .z(),
                    0xffedcb,
                );
                s.stroke(&path(12., 4.).q(8., -4., 2., -5.).end(), 0xffdcad, 1.3);
                s.stroke(&path(-14., 10.).q(-15., 4., -11., -2.).end(), 0xf7ca9d, 1.4);
            });
        },
    );
}

fn eye(s: &mut Canvas<'_>, p: Pose, side: f32) {
    let open = 1. - p.eyelid;
    let joy = p.happy.max(p.yawn * 0.48);
    let x = side * 35. - p.turn.abs() * side * 2.2;
    let y = 3. + p.pitch * 3. + side * p.turn * 1.7;
    let turn = 1. - 0.14 * (p.turn * side).max(0.);
    s.at(local(x, y, -3. * side, turn, 1.), |s| {
        let blush = (0.62 + p.happy * 0.28 + p.pet * 0.1).min(1.);
        s.haze(13. * side, 20.5, 21., 10., 0xff8461, blush);
        for j in -1..=1 {
            let u = side * 13. + j as f32 * 3.9;
            s.stroke(
                &path(u - 1.1, 22.7).l(u + 0.95, 19.6).end(),
                alpha(0xf37867, 0.57),
                1.22,
            );
        }
        let brow = -22.5 - p.surprise * 4.8 + p.happy * 4.;
        s.at(
            local(0., brow, side * (p.surprise * 8. - 4.), side, 1.),
            |s| {
                s.fill(
                    &path(-7., 1.)
                        .q(-3., -5., 5., -2.)
                        .q(9., 0., 7., 1.)
                        .q(-1., -0.7, -7., 1.)
                        .z(),
                    alpha(0xbf7e69, 0.64),
                );
            },
        );
        if open > 0.27 {
            let h = (open * 1.04).min(1.);
            s.at(
                local(
                    0.,
                    (1. - open) * 3.,
                    0.,
                    1. + 0.045 * p.surprise,
                    h * (1. + 0.055 * p.surprise),
                ),
                |s| {
                    let sclera = path(-17., 2.)
                        .c(-17., -10., -10., -18., 0., -18.)
                        .c(10., -18., 18., -10., 18., 2.)
                        .c(18., 13., 10., 18., 0., 18.)
                        .c(-11., 18., -17., 12., -17., 2.)
                        .z();
                    s.fill(
                        &sclera,
                        linear(0., -18., 0., 9., [0xb998aa, 0xffefea, 0xfff7ee]),
                    );
                    let ox = p.gaze[0] * 2.75 - side * 1.4;
                    let oy = p.gaze[1] * 1.6;
                    s.at(local(ox, oy + 0.4, -side * 3., 1., 1.), |s| {
                        s.joint(Joint::Iris, [-18., -21., 36., 42.], |s| {
                            s.fill(
                                &oval(0., 0., 13.85, 17.25),
                                linear(
                                    0.,
                                    -15.,
                                    0.,
                                    17.,
                                    [0x1e1838, 0x212655, 0x264884, 0x38a7ae, 0x9bffdf],
                                ),
                            );
                            s.fill(
                                &oval(0., -3., 9.2, 11.25),
                                linear(0., -10., 0., 9., [0x191932, 0x20204a, 0x24336b]),
                            );
                            s.fill(
                                &path(-11., 9.)
                                    .q(1., 17., 11., 8.)
                                    .q(9., 16., 0., 16.7)
                                    .q(-8., 16., -11., 9.)
                                    .z(),
                                alpha(0x76f6d6, 0.6),
                            );
                            for (x, y, r) in [
                                (-6., 12.5, 0.88),
                                (3.6, 13., 0.7),
                                (6.5, 11., 1.25),
                                (-9., 8., 0.65),
                            ] {
                                s.dot(x, y, r, 0xb2ffe7);
                            }
                            s.haze(-5.2, -9.6, 8., 7., 0x9e9fff, 0.47);
                            s.dot(-5.2, -9.6, 4.4, 0xfffefd);
                            s.dot(-9.5, -3., 1.56, 0xeef5ff);
                            s.dot(7., 4.5, 1.62, 0xd8fdff);
                            s.fill(&star(6., -5.7, 2.25, 2.8), alpha(0xadaaff, 0.67));
                        });
                    });
                    s.stroke(
                        &path(-16.7, 6.)
                            .c(-20., -22., 10., -27., 17., -3.)
                            .q(18., 2., 16.8, 7.)
                            .end(),
                        0x462635,
                        2.9,
                    );
                    s.fill(
                        &path(-16., -3.)
                            .c(-11., -24., 11., -23., 17., -3.)
                            .c(10., -20., -8., -19., -16., -3.)
                            .z(),
                        0x402237,
                    );
                    s.at(local(0., 0., 0., side, 1.), |s| {
                        s.fill(
                            &path(13., -10.)
                                .q(18., -5., 21., -8.)
                                .q(20., -4., 16., -4.)
                                .z(),
                            0x482337,
                        );
                    });
                },
            );
        } else {
            let bend = 9. - 23. * smooth_joy(joy);
            let y = joy * 3.;
            s.stroke(
                &path(-12., y).q(0., bend + y, 12., y - 0.5).end(),
                0x532f3d,
                3.5,
            );
            s.stroke(
                &path(side * 9., y + 1.)
                    .q(side * 13., y + 0.5, side * 15., y - 2.)
                    .end(),
                0x532f3d,
                1.9,
            );
        }
    });
}
fn smooth_joy(joy: f32) -> f32 {
    crate::motion::smooth((joy - 0.32) / 0.5)
}
fn mouth(s: &mut Canvas<'_>, p: Pose) {
    let y = 9. + p.pitch * 2.5;
    s.at(local(0., y, 0., 1., 1.), |s| {
        s.haze(0., 5., 22., 11., 0xfffdf4, 0.85);
        let openness =
            (p.yawn + 0.36 * p.happy + 0.52 * p.hang + p.eat * (0.32 + 0.3 * (p.t * 10.).cos()))
                .min(1.);
        if openness > 0.06 {
            let h = 2. + 14. * openness;
            let w = 4. + openness * 4.;
            let shape = path(-w, 6.)
                .q(-w + 1., 6. + h * 1.28, 0., 6. + h)
                .q(w - 1., 6. + h * 1.28, w, 6.)
                .q(0., 3., -w, 6.)
                .z();
            s.art(&shape, 0x6e3344, 0x5c2a35, 1.7);
            s.fill(&oval(0., 6. + h * 0.74, w * 0.55, h * 0.25), 0xf69389);
        }
        let nose = path(-4.5, -1.)
            .c(-4.8, -4., 5., -4.2, 4.5, -1.)
            .q(3., 2.4, 0., 2.4)
            .q(-2.8, 2.4, -4.5, -1.)
            .z();
        s.art(
            &nose,
            linear(0., -3., 0., 2., [0x995044, 0x562737]),
            0x60313a,
            0.9,
        );
        s.fill(&oval(-1.1, -1.55, 1.75, 0.56), 0xffc294);
        s.stroke(
            &path(-10., 4.9)
                .q(-7.7, 11.9, 0., 5.1)
                .q(7.7, 11.8, 10., 4.9)
                .end(),
            0x673339,
            2.15,
        );
    });
}

fn lantern(s: &mut Canvas<'_>, p: Pose) {
    let x = -4. + p.turn * 8.;
    let y = -58. + p.pitch * 4.;
    s.at(local(x, y, p.lantern, 1., 1.), |s| {
        s.joint(Joint::Wire, [-10., -54., 44., 61.], |s| {
            let wire = path(0., 1.)
                .c(-10., -17., -1., -49., 16., -49.)
                .q(29., -49., 28., -36.)
                .end();
            s.stroke(&wire, 0x864634, 4.2);
            s.stroke(
                &wire,
                linear(-5., 0., 29., 0., [0xffb744, 0xffef93, 0xffbc3d]),
                2.3,
            );
        });
        let a = (0.46 + (p.t * 2.7).sin() * 0.15 + p.hunt * 0.25) * (1. - p.sleep * 0.56);
        let x = 28.;
        let y = -34.;
        s.haze(x, y, 23., 23., 0xffbd44, a);
        let r = 11.7 + p.energy * 2. + 1.15 * p.hunt;
        s.art(
            &star(x, y, r, r * 1.07),
            radial(x, y, r, [0xffffed, 0xfffbb3, 0xffbd46]),
            0xab5e33,
            1.8,
        );
        s.stroke(&star(x, y, r - 2., r * 1.07 - 2.), 0xffec91, 1.2);
        s.fill(&star(x, y, r * 0.54, r * 0.62), 0xfffff1);
    });
}

pub(super) fn draw(s: &mut Canvas<'_>, p: Pose) {
    let nod = -p.breath * 1.6 - p.walk * (p.stride * 2.).cos() * 2.6
        + p.pet * (p.t * 4.4).cos() * 2.8
        + p.wash * (p.t * 5.).sin() * 1.9;
    let off_x =
        p.turn * 31. + p.gaze[0] * 2. - p.lie * 19. - p.stretch * 12. + p.hang * p.wind * 9.;
    let off_y = -149. + p.lie * 89. + p.stretch * 0.8 + p.compression * 29. + p.pitch * 5. + nod
        - p.hang * 6.
        + p.air * 4.
        + p.read * 5.
        + p.eat * 3.;
    let squash = p.compression * 0.065 + p.sleep * 0.04;
    s.at(
        local(off_x, off_y, p.head_roll, 1. + squash, 1. - squash),
        |s| {
            ear(s, p, 0);
            ear(s, p, 1);
            s.joint(Joint::Head, [-100., -61., 200., 124.], |s| {
                let head = path(0., -56.)
                    .c(43., -56., 66., -34., 76., -6.)
                    .q(79., 1., 86., -1.)
                    .q(84., 4., 80., 5.)
                    .q(87., 13., 94., 10.)
                    .q(93., 20., 84., 23.)
                    .l(89., 27.)
                    .q(81., 32., 71., 32.)
                    .q(73., 38., 68., 42.)
                    .l(65., 38.)
                    .q(57., 50., 34., 53.)
                    .l(37., 50.)
                    .q(25., 56., 8., 56.)
                    .l(11., 54.)
                    .q(-4., 58., -24., 54.)
                    .l(-22., 56.)
                    .q(-53., 55., -65., 39.)
                    .l(-69., 43.)
                    .q(-74., 39., -72., 33.)
                    .q(-83., 32., -89., 27.)
                    .l(-84., 23.)
                    .q(-93., 20., -94., 10.)
                    .q(-87., 13., -80., 5.)
                    .q(-84., 4., -86., -1.)
                    .q(-79., 1., -76., -6.)
                    .c(-68., -34., -43., -56., 0., -56.)
                    .z();
                s.art(
                    &head,
                    linear(
                        0.,
                        -56.,
                        0.,
                        57.,
                        [0xe5b7b2, 0xffe7c9, 0xfff4dd, 0xffebd5, 0xedbba9],
                    ),
                    EDGE,
                    2.55,
                );
                for side in [-1., 1.] {
                    cheek_fur(s, side);
                }
                s.haze(-20., -14., 55., 33., 0xfffae2, 0.76);
                s.fill(
                    &path(-61., 34.)
                        .q(-49., 48., -26., 49.)
                        .l(-31., 47.)
                        .q(-4., 54., 13., 49.)
                        .l(9., 52.)
                        .q(36., 48., 43., 45.)
                        .q(28., 55., 8., 55.)
                        .l(11., 53.)
                        .q(-12., 57., -27., 52.)
                        .l(-23., 54.)
                        .q(-49., 53., -61., 34.)
                        .z(),
                    alpha(0xffd0a9, 0.7),
                );
            });
            s.at(
                local(
                    p.turn * 15. + p.gaze[0] * 3.,
                    p.pitch * 6.,
                    p.turn * 1.8,
                    1. - p.turn.abs() * 0.06,
                    1.,
                ),
                |s| {
                    eye(s, p, -1.);
                    eye(s, p, 1.);
                    mouth(s, p);
                    if p.sleep > 0.72 {
                        // Attached to the nose, including the current head roll.
                        let age = (p.t * 0.21).fract();
                        let r = age.sqrt() * 10. * p.sleep;
                        let x = -3. - r * 0.78;
                        let y = 9. + p.pitch * 2.5 - r * 0.71;
                        if r > 0.5 {
                            s.fill(
                                &oval(x, y, r, r),
                                radial(x, y, r, [alpha(0xe6f9fe, 0.15), alpha(0x96ceec, 0.43)]),
                            );
                            s.stroke(&oval(x, y, r, r), alpha(0x91b6e3, 0.77), 1.);
                            s.dot(x - r * 0.4, y - r * 0.37, r * 0.2, 0xfffef3);
                        }
                    }
                },
            );
            fringe(s, p);
            lantern(s, p);
        },
    );
}
