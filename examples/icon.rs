//! Regenerate the multi-resolution shell icon from the same face rig.
use lumi::{
    art,
    ink::Canvas,
    motion::{Animator, Pose, Signal},
};
use tiny_skia::Pixmap;
fn main() {
    let mut anim = Animator::new(5);
    let mut pose = Pose::default();
    for i in 0..26 {
        pose = anim.frame(
            Signal {
                time: i as f32 / 60.,
                ..Default::default()
            },
            1. / 60.,
        );
    }
    pose.head_roll = -7.;
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    let mut ico = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut payload = Vec::new();
    for side in sizes {
        let mut image = Pixmap::new(side, side).unwrap();
        let scale = side as f32 / 210.;
        let mut ctx = Canvas::new(&mut image, scale);
        art::badge(&mut ctx, pose, 105., 135.);
        let png = image.encode_png().unwrap();
        ico.extend([side as u8, side as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend((png.len() as u32).to_le_bytes());
        ico.extend(((6 + 16 * sizes.len() + payload.len()) as u32).to_le_bytes());
        payload.extend(png);
    }
    ico.extend(payload);
    std::fs::write("assets/lumi.ico", ico).unwrap();
}
