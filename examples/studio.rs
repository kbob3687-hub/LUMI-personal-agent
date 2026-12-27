//! Deterministic off-screen render proof. Does not look at the user's screen.
use lumi::art;
use lumi::ink::*;
use lumi::motion::{Act::*, *};
use std::time::Instant;
use tiny_skia::Pixmap;

fn signal(act: Act, age: f32, time: f32) -> Signal {
    Signal {
        act,
        age,
        time,
        vx: if act.moving() { 150. } else { 0. },
        vy: if act == Air { -410. } else { 0. },
        direction: 1.,
        focus: 0.63,
        look: [0.17, -0.26],
        ..Signal::default()
    }
}
fn pose(act: Act, age: f32) -> Pose {
    let mut rig = Animator::new(7);
    let mut p = Pose::default();
    for i in 0..=(60. * age) as usize {
        p = rig.frame(signal(act, i as f32 / 60., i as f32 / 60.), 1. / 60.);
    }
    p
}
fn main() {
    std::fs::create_dir_all(".qa").unwrap();
    let mut sheet = Pixmap::new(1440, 1296).unwrap();
    let mut s = Canvas::new(&mut sheet, 1.);
    for (i, act) in [
        Sit, Listen, Wave, Pet, Walk, Air, Held, Land, Lounge, Sleep, Stretch, Yawn, Study, Snack,
        Wash, Hunt,
    ]
    .into_iter()
    .enumerate()
    {
        let x = (i % 4) as f32 * 360.;
        let y = (i / 4) as f32 * 324.;
        let tint = if (i + i / 4) % 2 == 0 {
            0x393959
        } else {
            0xe3eafa
        };
        s.fill(&round(x, y, 360., 324., 0.), tint);
        s.stroke(
            &path(x, y + 303.).l(x + 360., y + 303.).end(),
            alpha(0x8b8ba6, 0.65),
            1.,
        );
        let age = if act == Land { 0.1 } else { 1.23 };
        art::draw(&mut s, pose(act, age), x + 180., y + 303., 0.90);
    }
    sheet.save_png(".qa/actions.png").unwrap();
    let mut p = pose(Sit, 0.68);
    p.head_roll = -9.;
    art::render(p, 2.5).save_png(".qa/portrait.png").unwrap();
    for (k, act) in [("idle", Sit), ("sleep", Sleep), ("walk", Walk)] {
        let mut anim = Animator::new(45);
        let now = Instant::now();
        let mut total = 0;
        for i in 0..240 {
            let t = i as f32 / 30.;
            let p = anim.frame(signal(act, t, t), 1. / 30.);
            let img = art::render(p, 0.56);
            total += std::hint::black_box(img.data()[12200] as u32);
        }
        println!(
            "{k}: {:.3} ms/frame ({total})",
            now.elapsed().as_secs_f64() * 1000. / 240.
        );
    }
}
