//! Art review sheets drawn by the production layer compositor.
use lumi::{
    art,
    ink::*,
    motion::{Act::*, Animator, Signal},
};
use tiny_skia::{Pixmap, PixmapPaint, Transform};
fn main() {
    let mut fast = art::Renderer::default();
    let mut sheet = Pixmap::new(1488, 1336).unwrap();
    let mut c = Canvas::new(&mut sheet, 1.);
    c.fill(
        &round(0., 0., 1488., 1336., 0.),
        linear(0., 0., 0., 1336., [0x25264b, 0x535483, 0x7e84ad]),
    );
    let mut n = 0;
    for (act, ages) in [
        (Hunt, [0.38, 1.1, 1.93, 2.24, 3.04, 3.52]),
        (Snack, [0.64, 1.39, 2.21, 2.68, 2.83, 3.]),
        (Walk, [0.46, 0.60, 0.74, 0.88, 1.02, 1.16]),
        (Wave, [0.29, 0.55, 0.81, 1.22, 1.53, 1.76]),
        (Study, [0.7, 1.93, 2.11, 2.24, 2.37, 2.56]),
        (Sleep, [0.21, 0.50, 0.82, 1.4, 2.55, 4.41]),
    ] {
        let mut anim = Animator::new(91);
        let mut t = 0.;
        for age in ages {
            let mut p = Default::default();
            while t <= age {
                let s = Signal {
                    act,
                    time: t,
                    age: t,
                    direction: 1.,
                    vx: if act == Walk { 143. } else { 0. },
                    ..Default::default()
                };
                p = anim.frame(s, 1. / 60.);
                t += 1. / 60.;
            }
            let x = n % 6 * 248;
            let y = n / 6 * 222;
            let img = fast.paint(p, 0.62);
            sheet.draw_pixmap(
                x,
                y,
                img.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
            n += 1;
        }
    }
    std::fs::create_dir_all(".qa").unwrap();
    sheet.save_png(".qa/gestures.png").unwrap();
}
