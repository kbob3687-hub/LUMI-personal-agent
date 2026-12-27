//! Compare exact vector rendering with the same curves cached per bone.
use lumi::{
    art::{self, Renderer},
    motion::{Act::*, Animator, Signal},
};
use std::time::Instant;
fn main() {
    std::fs::create_dir_all(".qa").unwrap();
    let mut fast = Renderer::default();
    for scale in [0.56, 0.84, 1.12] {
        for act in [Sit, Walk, Sleep] {
            let mut rig = Animator::new(67);
            let poses: Vec<_> = (0..80)
                .map(|i| {
                    let t = i as f32 / 27.;
                    rig.frame(
                        Signal {
                            act,
                            age: t,
                            time: t,
                            vx: if act == Walk { 138. } else { 0. },
                            ..Default::default()
                        },
                        1. / 27.,
                    )
                })
                .collect();
            let start = Instant::now();
            for p in &poses {
                std::hint::black_box(art::render(*p, scale));
            }
            let vector = start.elapsed().as_secs_f64() * 1000. / poses.len() as f64;
            let start = Instant::now();
            for p in &poses {
                std::hint::black_box(fast.paint(*p, scale));
            }
            let cache = start.elapsed().as_secs_f64() * 1000. / poses.len() as f64;
            let exact = art::render(poses[50], scale);
            let bitmap = fast.paint(poses[50], scale);
            let mae = bitmap
                .data()
                .iter()
                .zip(exact.data())
                .map(|(a, b)| a.abs_diff(*b) as f64)
                .sum::<f64>()
                / exact.data().len() as f64;
            bitmap
                .save_png(format!(".qa/cache-{act:?}-{scale}.png"))
                .unwrap();
            println!(
                "{scale:.2} {act:?} vector {vector:.3} ms, cached {cache:.3} ms, MAE {mae:.3}/255"
            );
        }
    }
}
