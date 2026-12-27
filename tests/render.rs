use lumi::{
    art::{self, Renderer},
    motion::{Act, Act::*, Animator, Signal},
};

const ACTIONS: [Act; 18] = [
    Sit, Listen, Walk, Crouch, Air, Land, Held, Lounge, Sleep, Stretch, Wash, Wave, Pet, Snack,
    Hunt, Study, Yawn, Follow,
];

#[test]
fn the_animator_keeps_a_transparent_margin_and_premultiplied_colors() {
    let mut stage = Renderer::default();
    let mut rig = Animator::new(2026);
    for (i, act) in ACTIONS.into_iter().enumerate() {
        for step in 1..=44 {
            let direction = if i % 2 == 0 { 1. } else { -1. };
            let t = step as f32 / 10.;
            let p = rig.frame(
                Signal {
                    act,
                    time: t + i as f32 * 4.4,
                    age: t,
                    direction,
                    stars: 3,
                    vx: if act.moving() { direction * 195. } else { 0. },
                    vy: if act == Air {
                        450. * (t * 3.).sin()
                    } else {
                        0.
                    },
                    ..Default::default()
                },
                0.1,
            );
            if ![1, 4, 12, 19, 28, 39].contains(&step) {
                continue;
            }
            let img = stage.paint(p, 0.56);
            let w = img.width() as usize;
            let h = img.height() as usize;
            let mut solid = 0;
            for (index, c) in img.data().as_chunks::<4>().0.iter().enumerate() {
                assert!(c[..3].iter().all(|v| *v <= c[3]), "{act:?} t={t} {c:?}");
                if c[3] > 170 {
                    solid += 1;
                }
                let (x, y) = (index % w, index / w);
                if x == 0 || x + 1 == w || y == 0 || y + 1 == h {
                    assert!(c[3] < 12, "clipped {act:?} t={t} ({x},{y}) {c:?}");
                }
            }
            assert!(solid > w * h / 9, "empty or nearly invisible {act:?}");
        }
    }
}

#[test]
fn switching_dpi_rebuilds_tiles_and_tracks_the_vector_reference() {
    let mut stage = Renderer::default();
    let mut rig = Animator::new(44);
    let mut reference = Vec::new();
    for (ix, scale) in [0.40, 0.56, 0.84, 1.125, 0.40].into_iter().enumerate() {
        let p = rig.frame(
            Signal {
                act: [Hunt, Walk, Study, Sleep, Wave][ix],
                time: 1.4,
                age: 1.4,
                ..Default::default()
            },
            0.24,
        );
        if ix == 0 {
            reference.push(p);
        }
        let p = if ix == 4 { reference[0] } else { p };
        let a = art::render(p, scale);
        let b = stage.paint(p, scale);
        assert_eq!((a.width(), a.height()), (b.width(), b.height()));
        let error = a
            .data()
            .iter()
            .zip(b.data())
            .map(|(l, r)| l.abs_diff(*r) as f64)
            .sum::<f64>()
            / a.data().len() as f64;
        assert!(error < 3.0, "reference MAE {error} at {scale}");
    }
}
