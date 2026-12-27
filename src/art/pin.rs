//! Enamel brooches. The same paths appear on the printed stamp, in the
//! collection, and pinned to the scarf. Design space is about 40 px across.
use super::*;
const RIM: Hue = 0x6a3b49;
const BRASS: Hue = 0xa66135;
const GOLD: Hue = 0xffc259;
const WHITE: Hue = 0xffffff;
const MILK: Hue = 0xfffbe1;
fn gold() -> Dye {
    linear(-8., -17., 7., 19., [0xfffdbe, 0xffd369, 0xe98134, 0xffcc62])
}
fn petal(s: &mut Canvas<'_>, color: Hue) {
    let t = path(0., 1.)
        .c(-3., -2., -13., -11., -6., -17.)
        .q(-2., -20., 0., -16.)
        .q(4., -21., 7., -16.)
        .c(11., -10., 3., -1., 0., 1.)
        .z();
    s.art(
        &t,
        linear(0., -18., 0., 0., [0xfff7e2, color, 0xe06575]),
        RIM,
        1.8,
    );
    s.stroke(&path(0., -3.).l(-2., -10.).end(), 0xffede0, 1.5);
}

pub fn draw(s: &mut Canvas<'_>, id: u8) {
    match id {
        0 => {
            let card = round(-17., -11., 34., 24., 4.5);
            s.art(
                &card,
                linear(-9., -9., 4., 17., [0xffffe4, 0xffd0a2]),
                RIM,
                2.4,
            );
            for side in [-1., 1.] {
                s.stroke(&path(0., -1.).l(side * 15., 11.).end(), 0xcd754a, 1.5);
            }
            s.art(
                &path(-16., -8.)
                    .q(-15., -12., -12., -12.)
                    .l(13., -12.)
                    .q(17., -12., 17., -8.)
                    .l(3., 3.)
                    .q(0., 6., -4., 3.)
                    .z(),
                MILK,
                RIM,
                2.,
            );
            s.art(&oval(0., 2., 5., 5.), 0xde5066, RIM, 1.6);
            s.fill(&star(0., 2., 3., 3.5), 0xffe190);
        }
        1 => {
            s.stroke(&path(-4., 13.).q(4., 1., -3., -7.).end(), RIM, 5.);
            s.stroke(&path(-4., 13.).q(4., 1., -3., -7.).end(), GOLD, 2.);
            for (d, h) in [(-1., 1.), (1., 0.78)] {
                s.at(local(0., 3., if d > 0. { 10. } else { -8. }, d, h), |s| {
                    s.art(
                        &path(0., 0.).q(-5., -18., 16., -19.).q(21., 0., 0., 0.).z(),
                        linear(1., -18., 9., 1., [0xfff4ab, 0x95df83, 0x28ac8c]),
                        RIM,
                        2.25,
                    );
                    s.stroke(&path(0., 0.).q(4., -7., 11., -13.).end(), MILK, 2.);
                });
            }
            s.art(&oval(-4., 12., 5., 5.), gold(), RIM, 1.9);
        }
        2 => {
            s.art(
                &path(1., -19.)
                    .c(4., -10., 17., -2., 12., 10.)
                    .c(8., 22., -12., 20., -13., 6.)
                    .q(-14., -4., 1., -19.)
                    .z(),
                radial(-4., -2., 22., [0xc9fffb, 0x43d0e7, 0x4b70c3]),
                RIM,
                2.4,
            );
            s.stroke(&path(-7., 3.).q(-7., -3., -1., -8.).end(), WHITE, 3.);
            s.fill(&star(5., 8., 5., 6.), 0xfff9bb);
        }
        3 => {
            s.art(
                &path(-19., -2.)
                    .l(-10., 12.)
                    .l(11., 12.)
                    .l(19., -2.)
                    .l(0., 3.)
                    .z(),
                linear(0., -2., 0., 12., [0xffc675, 0xf1775d]),
                RIM,
                2.2,
            );
            s.art(
                &path(-10., 0.).l(1., -16.).l(11., 0.).l(0., 4.).z(),
                MILK,
                RIM,
                2.,
            );
            s.fill(&path(1., -13.).l(8., 0.).l(0., 2.).z(), 0xffbc67);
            s.stroke(&path(1., 4.).l(-10., 11.).end(), RIM, 1.6);
            s.stroke(&path(0., 4.).l(9., 10.).end(), 0xffeac0, 1.7);
        }
        4 => {
            for j in 0..5 {
                s.at(local(0., 0., j as f32 * 72., 1., 1.), |s| {
                    petal(s, 0xffa0a2)
                });
            }
            s.art(&oval(0., 0., 5., 5.), gold(), BRASS, 2.);
            s.dot(-1., -1.5, 1.8, MILK);
        }
        5 => {
            for d in [-1., 1.] {
                s.at(local(0., 0., 0., d, 1.), |s| {
                    s.stroke(&path(2., -8.).q(2., -15., 7., -16.).end(), RIM, 2.);
                    s.dot(7., -16., 2.5, GOLD);
                    s.art(
                        &path(0., -4.)
                            .c(19., -17., 21., 3., 13., 6.)
                            .q(6., 10., 0., -4.)
                            .z(),
                        linear(10., -7., 10., 7., [0xe1faff, 0x7fd1e6]),
                        RIM,
                        1.9,
                    );
                    s.stroke(&path(2., -3.).l(12., 1.).end(), 0xf6faff, 1.6);
                });
            }
            s.art(
                &oval(0., 6., 7.6, 11.),
                radial(0., 12., 17., [MILK, 0xffe863, 0xe87729]),
                RIM,
                2.2,
            );
            s.art(&oval(0., -6., 5.7, 5.2), 0x4c4563, RIM, 1.4);
            s.fill(&star(0., 9., 5., 6.), WHITE);
        }
        6 => {
            for i in -2..=2 {
                s.at(
                    local(0., 11., i as f32 * 24., 1., 1. - 0.095 * (i as f32).abs()),
                    |s| {
                        s.art(
                            &path(-2., 1.)
                                .q(-11., -22., -5., -25.)
                                .q(0., -30., 6., -24.)
                                .q(9., -19., 1., 1.)
                                .z(),
                            linear(0., -26., 0., 0., [MILK, 0xffb99d, 0xb45277]),
                            RIM,
                            1.9,
                        );
                        s.stroke(&path(0., -6.).l(-2., -20.).end(), 0xffedbf, 1.4);
                    },
                );
            }
            s.art(
                &oval(0., 8., 6.8, 6.8),
                radial(-2., 5., 10., [WHITE, 0xffefdb, 0x998acb]),
                BRASS,
                2.,
            );
        }
        7 => {
            s.art(
                &path(14., -19.)
                    .q(-7., -18., -8., -5.)
                    .l(-2., -8.)
                    .q(-12., -3., -10., 9.)
                    .q(0., 11., 6., 4.)
                    .l(0., 4.)
                    .q(15., -1., 14., -19.)
                    .z(),
                linear(-10., -14., 8., 7., [0xf7feff, 0xa9edff, 0x7f79ce]),
                RIM,
                2.2,
            );
            let stem = path(-15., 17.).q(3., 0., 9., -12.).end();
            s.stroke(&stem, RIM, 3.7);
            s.stroke(&stem, 0xffdd83, 1.8);
        }
        8 => {
            s.stroke(&path(-2., 17.).l(0., 3.).end(), RIM, 3.7);
            s.art(
                &path(-1., 9.)
                    .l(-12., 11.)
                    .l(-10., 6.)
                    .l(-19., -1.)
                    .l(-14., -3.)
                    .l(-15., -11.)
                    .l(-6., -7.)
                    .l(0., -19.)
                    .l(6., -7.)
                    .l(15., -11.)
                    .l(14., -3.)
                    .l(19., -1.)
                    .l(10., 6.)
                    .l(12., 11.)
                    .l(1., 9.)
                    .z(),
                linear(0., -16., 0., 10., [0xffdc5d, 0xff9349, 0xd44439]),
                RIM,
                2.,
            );
            s.stroke(&path(-1., 11.).l(0., -11.).end(), 0xffed8b, 2.);
            for d in [-1., 1.] {
                s.stroke(&path(0., 5.).l(11. * d, -3.).end(), 0xffd483, 1.5);
            }
        }
        9 => {
            s.art(
                &path(2., -17.)
                    .c(-20., -20., -24., 12., -4., 16.)
                    .q(10., 19., 17., 5.)
                    .c(0., 13., -11., -6., 2., -17.)
                    .z(),
                gold(),
                RIM,
                2.25,
            );
            s.art(&star(10., -7., 8., 10.), 0xfff7b7, BRASS, 1.9);
            s.stroke(&path(-12., 4.).q(-15., -3., -9., -10.).end(), MILK, 1.8);
        }
        10 => {
            for (c, w) in [(0x4b4c82, 6.), (0xc1f5ff, 2.8)] {
                for j in 0..6 {
                    s.at(local(0., 0., j as f32 * 60., 1., 1.), |s| {
                        s.stroke(&path(0., 0.).l(0., -17.).end(), c, w);
                        s.stroke(&path(-5., -12.).l(0., -8.).l(5., -12.).end(), c, w);
                    });
                }
            }
            s.art(&oval(0., 0., 5., 5.), WHITE, 0x6299e5, 2.);
        }
        11 => {
            s.at(local(0., 0., 33., 1., 1.), |s| {
                let shaft = path(-2., -4.)
                    .l(-2., 18.)
                    .l(8., 18.)
                    .l(8., 13.)
                    .l(3., 13.)
                    .l(3., 10.)
                    .l(8., 10.)
                    .l(8., 6.)
                    .l(3., 6.)
                    .l(3., -4.)
                    .z();
                s.art(&shaft, gold(), RIM, 2.);
                s.art(&star(0., -7., 13., 14.), gold(), RIM, 2.35);
                s.art(&oval(0., -7., 4.2, 4.2), 0xa7eff1, BRASS, 1.75);
            });
        }
        _ => {}
    }
}
