//! Reproduce the full storybook contact sheet from the live character rig.
use lumi::{
    art::{self, pin, postcard},
    ink::{Canvas, color, local, oval, round},
    letters::LETTERS,
    motion::{Act, Animator, Pose, Signal},
};
use tiny_skia::{Pixmap, PixmapPaint, Transform};
fn main() {
    std::fs::create_dir_all("docs/media").unwrap();
    std::fs::create_dir_all(".qa").unwrap();
    let mut sheet = Pixmap::new(1100, 1186).unwrap();
    sheet.fill(color(0xefe8dc));
    let mut worn = Pixmap::new(1120, 840).unwrap();
    worn.fill(color(0xdfe4f5));
    let mut renderer = art::Renderer::default();
    for i in 0..LETTERS.len() {
        let x = 18 + 270 * (i % 4) as i32;
        let y = 18 + 386 * (i / 4) as i32;
        let scene = postcard::illustration(i, 1., true);
        let mut c = Canvas::new(&mut sheet, 1.);
        let (left, top) = (x as f32, y as f32);
        c.fill(&round(left + 2., top + 3., 254., 372., 3.), 0xd8cdbb);
        c.art(&round(left, top, 254., 372., 3.), 0xfffcf5, 0xdecfbe, 0.8);
        c.image.draw_pixmap(
            x + 4,
            y + 4,
            scene.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
        c.at(local(left + 127., top + 342., 0., 1., 1.), |s| {
            for d in [-1., 1.] {
                s.fill(&round(71. * d - 33., -0.5, 66., 1., 0.5), 0xe3d7c5);
                s.dot(32. * d, 0., 1.7, 0xd6b897);
            }
            s.fill(&oval(0., 0., 24., 24.), 0xf6edde);
            pin::draw(s, i as u8);
        });
        let mut rig = Animator::new(123);
        let mut pose = Pose::default();
        for frame in 1..=42 {
            pose = rig.frame(
                Signal {
                    act: Act::Sit,
                    time: frame as f32 / 30.,
                    age: frame as f32 / 30.,
                    pin: Some(i as u8),
                    ..Default::default()
                },
                1. / 30.,
            );
        }
        let img = renderer.paint(pose, 0.84);
        worn.draw_pixmap(
            280 * (i % 4) as i32 - 28,
            280 * (i / 4) as i32 - 20,
            img.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    sheet.save_png("docs/media/letters.png").unwrap();
    worn.save_png(".qa/pins.png").unwrap();
}
