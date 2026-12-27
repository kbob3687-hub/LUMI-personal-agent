//! LUMI is drawn from joint-local curves. The reference painting is never
//! sampled, scaled, or deformed by the animator.
mod body;
mod head;
pub mod pin;
pub mod postcard;
mod tail;
use crate::ink::*;
use crate::motion::Pose;
use tiny_skia::Pixmap;
pub const WIDTH: f32 = 400.;
pub const HEIGHT: f32 = 360.;
pub const FOOT_X: f32 = 200.;
pub const FOOT_Y: f32 = 337.;
const INK: Hue = 0x382941;
const EDGE: Hue = 0x75444b;

/// Persistent layer cache owned by exactly one desktop renderer. Switching
/// DPI or pet size drops old tiles rather than keeping one set per monitor.
#[derive(Default)]
pub struct Renderer {
    parts: Parts,
    buffer: Option<Pixmap>,
}
impl Renderer {
    pub fn paint(&mut self, p: Pose, scale: f32) -> &Pixmap {
        if self.parts.scale != scale {
            self.parts = Parts::default();
            self.parts.scale = scale;
            self.buffer = None;
        }
        let target = self.buffer.get_or_insert_with(|| {
            Pixmap::new(
                (WIDTH * scale).ceil() as u32,
                (HEIGHT * scale).ceil() as u32,
            )
            .unwrap()
        });
        target.data_mut().fill(0);
        let mut s = Canvas::new(target, scale);
        s.parts = Some(&mut self.parts);
        draw(&mut s, p, FOOT_X, FOOT_Y, 1.);
        target
    }
}

pub fn badge(s: &mut Canvas<'_>, p: Pose, x: f32, y: f32) {
    s.at(local(x, y + 149., 0., 1., 1.), |s| head::draw(s, p));
}

pub fn render(p: Pose, scale: f32) -> Pixmap {
    let mut image = Pixmap::new(
        (WIDTH * scale).ceil() as u32,
        (HEIGHT * scale).ceil() as u32,
    )
    .unwrap();
    let mut s = Canvas::new(&mut image, scale);
    draw(&mut s, p, FOOT_X, FOOT_Y, 1.);
    image
}

pub fn draw(s: &mut Canvas<'_>, p: Pose, x: f32, y: f32, scale: f32) {
    s.at(local(x, y, 0., scale, scale), |s| {
        if p.side != 0. {
            s.at(local(0., 0., 0., p.side, 1.), |s| twig(s, p.t));
        }
        if p.hang + p.air < 0.9 {
            s.haze(
                7.,
                -2.,
                101. + p.lie * 38.,
                6.4,
                0x2b173d,
                0.25 * (1. - p.air - p.hang),
            );
        }
        tail::draw(s, p);
        body::torso(s, p);
        body::paws(s, p, false);
        head::draw(s, p);
        props(s, p);
        body::paws(s, p, true);
        glints(s, p);
    });
}
fn twig(s: &mut Canvas<'_>, time: f32) {
    let b = path(-104., 0.)
        .q(-86., -10., -54., -5.)
        .c(23., -2., 102., -9., 199., -16.)
        .l(199., 12.)
        .q(128., 5., 72., 11.)
        .c(21., 16., -46., 8., -94., 7.)
        .q(-111., 4., -104., 0.)
        .z();
    s.art(
        &b,
        linear(0., -10., 0., 15., [0xd09b71, 0x815064, 0x483151]),
        0x392942,
        2.5,
    );
    s.stroke(&path(-100., 2.).q(88., 2., 187., -10.).end(), 0xfad48f, 2.4);
    for (x, y, a, dir) in [
        (-90., 3., -11., -1.),
        (-92., 2., 35., -1.),
        (135., -7., -48., 1.),
        (161., -10., -14., 1.),
    ] {
        s.at(local(x, y, a + (time * 1.6 + x).sin() * 3., dir, 1.), |s| {
            let leaf = path(0., 0.)
                .c(4., -19., 29., -21., 43., -13.)
                .q(22., 9., 0., 0.)
                .z();
            s.art(
                &leaf,
                linear(0., 2., 7., -18., [0x1c7c89, 0x85dec2]),
                0x39425a,
                2.4,
            );
            s.stroke(&path(1., -1.).q(17., -10., 33., -12.).end(), 0xabf1ca, 1.6);
        });
    }
    s.fill(&star(-108., -13., 8., 11.), 0xffdb77);
}
fn props(s: &mut Canvas<'_>, p: Pose) {
    if p.read > 0.16 {
        s.at(
            local(0., -27., (p.t * 1.8).sin() * 2., p.read, p.read),
            |s| {
                for d in [-1., 1.] {
                    s.at(local(0., 0., 0., d, 1.), |s| {
                        let cover = path(0., -21.)
                            .q(23., -30., 47., -28.)
                            .l(52., 9.)
                            .q(23., 7., 0., 18.)
                            .z();
                        s.art(
                            &cover,
                            linear(0., -27., 42., 12., [0x23314e, 0x4e5688]),
                            0x29263e,
                            2.4,
                        );
                        s.stroke(&path(1., -19.).q(23., -28., 45., -26.).end(), 0xffe6bb, 3.);
                        s.stroke(
                            &path(5., -14.)
                                .q(23., -21., 41., -20.)
                                .l(44., 3.)
                                .q(26., 2., 6., 10.)
                                .z(),
                            0xf3bb69,
                            1.1,
                        );
                        s.fill(&star(25., -6., 5., 7.), 0xffdc89);
                        s.dot(13., -9., 1.3, 0xffdc89);
                        s.dot(33., -3., 1.1, 0xffdc89);
                    });
                }
                s.fill(
                    &path(-3., -21.).l(3., -21.).l(4., 19.).l(-3., 19.).z(),
                    0x328780,
                );
                s.fill(
                    &path(19., -24.)
                        .l(24., -25.)
                        .l(25., -11.)
                        .l(22., -14.)
                        .l(19., -11.)
                        .z(),
                    0xf16c63,
                );
                // The binding is fixed, the outside corner curls as it goes by.
                let turn = ((p.book_age + 0.6) % 3.45 - 2.32) / 0.76;
                if (0.0..=1.).contains(&turn) {
                    let phi = crate::motion::smooth(turn) * std::f32::consts::PI;
                    let (rise, across) = phi.sin_cos();
                    let x = 44. * across;
                    let top = -28. - rise * 21.;
                    let leaf = path(0., -20.)
                        .q(x * 0.46, top - 4., x, top)
                        .q(x * 1.02 + rise * 8., top + 8., x * 0.94, top + 14.)
                        .q(x * 0.5, top + 5., 0., -16.)
                        .z();
                    s.art(
                        &leaf,
                        linear(0., top, 0., -16., [0xfff8de, 0xe9c9a1]),
                        0x8e6481,
                        1.,
                    );
                    s.stroke(
                        &path(x * 0.3, top + 5.).l(x * 0.81, top + 3.).end(),
                        0xb69081,
                        1.,
                    );
                }
            },
        );
    }
    let remaining = p.eat * crate::motion::smooth((2.82 - p.snack_age) / 0.38);
    if remaining > 0.13 {
        let bite = crate::motion::pulse(p.snack_age, 0.81, 0.25)
            .max(crate::motion::pulse(p.snack_age, 1.70, 0.25))
            .max(crate::motion::pulse(p.snack_age, 2.58, 0.23));
        s.at(
            local(
                0.,
                -82. + (p.t * 10.).sin() * 3. - bite * 16.,
                (p.t * 3.).cos() * 6.,
                remaining,
                remaining,
            ),
            |s| {
                let top = if p.snack_age < 0.87 {
                    path(-10., -10.)
                        .q(-5., -27., 0., -26.)
                        .q(7., -27., 11., -11.)
                } else {
                    path(-10., -10.)
                        .q(-8., -4., -3., -7.)
                        .q(-1., -2., 4., -8.)
                        .q(8., -6., 11., -11.)
                };
                let side = if p.snack_age < 1.75 {
                    top.q(34., -6., 18., 6.)
                } else {
                    top.q(10., -6., 14., -3.).q(9., 2., 18., 6.)
                };
                let cookie = side
                    .q(25., 31., 0., 18.)
                    .q(-26., 31., -18., 6.)
                    .q(-34., -6., -10., -10.)
                    .z();
                s.art(
                    &cookie,
                    linear(0., -21., 0., 20., [0xffdf84, 0xffbb55, 0xca6726]),
                    0x824339,
                    2.4,
                );
                if p.snack_age < 0.87 {
                    s.stroke(&path(-18., -4.).l(-7., -6.).l(0., -20.).end(), 0xffef9e, 2.);
                    s.dot(0., -8., 2., 0xa85932);
                }
                for (x, y) in [(-6., 4.), (8., 2.), (4., 11.)] {
                    s.dot(x, y, 2., 0xa85932);
                }
            },
        );
    }
}

fn glints(s: &mut Canvas<'_>, p: Pose) {
    if p.eat > 0.08 {
        for hit in [0.87, 1.75, 2.56] {
            let u = (p.snack_age - hit) / 0.54;
            if (0.0..1.).contains(&u) {
                for (index, dx) in [-1., 1., 0.57, -0.46].into_iter().enumerate() {
                    let x = dx * (12. + 24. * u);
                    let y = -103. + 54. * u * u - (21. - 4. * index as f32) * u;
                    s.dot(x, y, 2.3 - 1.9 * u, 0xe59439);
                }
            }
        }
    }
    let brilliance =
        p.hunt * crate::motion::smooth((crate::ritual::RETURN + 0.42 - p.chase_age) / 0.5);
    if brilliance > 0.05 {
        let side = p.tail_side.signum();
        let [x, y] = crate::ritual::light(p.chase_age, side);
        for i in 1..7 {
            let u = p.chase_age - i as f32 * 0.024;
            let [past_x, past_y] = crate::ritual::light(u, side);
            s.dot(
                past_x,
                past_y,
                (7. - i as f32) * 0.49,
                alpha(0xffbd54, 0.57 * brilliance),
            );
        }
        let flash = crate::motion::pulse(p.chase_age, crate::ritual::RETURN, 0.36);
        let size = brilliance * (1. + flash * 0.88);
        s.haze(
            x,
            y,
            23. + flash * 16.,
            23. + flash * 16.,
            0xffc337,
            brilliance * 0.69,
        );
        s.art(&star(x, y, 9. * size, 11. * size), 0xfffbb1, 0xfaa143, 1.4);
    }
    if p.pet > 0.04 || p.wave > 0.04 {
        for i in 0..4 {
            let age = (p.t * 0.76 + i as f32 * 0.25).fract();
            let k = (std::f32::consts::PI * age).sin() * (p.pet + p.wave);
            let side = if i % 2 == 0 { 1. } else { -1. };
            let x = side * (99. + 18. * age);
            let y = -148. - 76. * age;
            let r = (5. + i as f32) * k;
            if r > 0.5 {
                s.haze(x, y, r * 2., r * 2., 0xffd767, 0.46 * k);
                s.art(&star(x, y, r, r * 1.35), 0xffffc6, 0xf3a443, 1.4);
            }
        }
    }
}
