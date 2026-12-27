//! Render an illustrated demo of the actual desktop rig, gravity and inertia.
//! All cues are explicit. This never reads a window, profile, or screenshot.
#[path = "showcase/palette.rs"]
mod palette;
use lumi::{
    art::{self, Renderer},
    habitat::{Area, Environment, World},
    ink::{Canvas, local},
    life::Life,
    motion::{Act::*, Animator, Pose},
    sky,
};
use std::{borrow::Cow, fs::File, io::BufWriter, path::Path};
use tiny_skia::{Pixmap, PixmapPaint, Transform};

const WIDTH: usize = 560;
const HEIGHT: usize = 340;
const FLOOR: f32 = 311.;
const SCALE: f32 = 0.731;
const FRAMES: usize = 316;
const FPS: usize = 20;
const DEST: &str = "docs/media/lumi.gif";

#[derive(Clone, Copy)]
struct Snapshot {
    pose: Pose,
    x: f32,
    y: f32,
}
fn sequence(seed: u32, animate: bool) -> Vec<Snapshot> {
    let e = Environment {
        area: Area {
            left: 0.,
            top: 0.,
            right: WIDTH as f32,
            bottom: FLOOR,
        },
        scale: SCALE,
        night: true,
        ..Default::default()
    };
    let mut w = World::new(e, seed);
    let mut l = Life {
        light: 79,
        ..Default::default()
    };
    let mut rig = Animator::new(874);
    let mut p = Pose::default();
    let mut frames = Vec::with_capacity(FRAMES);
    // Warm the springs in the same orientation as the final landing.
    if animate {
        let mut s = w.signal(&l, e);
        s.act = Walk;
        s.direction = 1.;
        for _ in 0..80 {
            p = rig.frame(s, 0.016);
        }
        s.act = Wave;
        for _ in 0..39 {
            p = rig.frame(s, 0.016);
        }
    }
    for i in 0..FRAMES {
        match i {
            25 => {
                w.interact(&mut l, Walk);
                w.action.duration = 1.51;
            }
            55 => w.interact(&mut l, Listen),
            71 => w.interact(&mut l, Hunt),
            171 => {
                w.face = 1.;
                w.interact(&mut l, Crouch);
            }
            205 => w.interact(&mut l, Pet),
            229 => w.interact(&mut l, Sleep),
            277 => w.interact(&mut l, Stretch),
            302 => w.interact(&mut l, Wave),
            _ => (),
        }
        for _ in 0..3 {
            w.tick(&mut l, e, 1. / 60.);
            if animate {
                p = rig.frame(w.signal(&l, e), 1. / 60.);
            }
        }
        frames.push(Snapshot {
            pose: p,
            x: w.x,
            y: w.y,
        });
    }
    frames
}
fn background() -> Pixmap {
    let mut img = Pixmap::new(WIDTH as u32, HEIGHT as u32).unwrap();
    let k = HEIGHT as f32 / 259.;
    let mut s = Canvas::new(&mut img, k);
    s.at(local(-363., 0., 0., 1., 1.), |s| {
        sky::landscape(s, 22, false)
    });
    for i in 0..14 {
        let x = 9. + ((i * 79) % 404) as f32;
        let y = 224. + ((i * 7) % 21) as f32 + (i as f32 * 7.).cos() * 12.;
        let r = 0.92 + ((i * 3) % 7) as f32 * 0.115;
        s.haze(x, y, 5. * r, 5. * r, 0xffda8a, 0.42);
        s.dot(x, y, r, 0xffdc8b);
    }
    // Stationary, low-amplitude triangular dither softens narrow palette
    // bands in the GIF sky without changing the desktop pet's linework.
    let mut grain = 0x19e2_d5a1u32;
    let mut next = || {
        grain ^= grain << 13;
        grain ^= grain >> 17;
        grain ^= grain << 5;
        (grain % 5) as i16
    };
    for pixel in img.data_mut().as_chunks_mut::<4>().0 {
        let amount = next() - next();
        for component in &mut pixel[..3] {
            *component = (i16::from(*component) + amount).clamp(0, 255) as u8;
        }
    }
    img
}
fn compose(bg: &Pixmap, renderer: &mut Renderer, s: Snapshot) -> Pixmap {
    let mut img = bg.clone();
    let height = (FLOOR - s.y).max(0.);
    Canvas::new(&mut img, 1.).haze(
        s.x + 4.,
        FLOOR - 1.,
        97. - 0.26 * height,
        9.,
        0x161337,
        0.59 - height * 0.003,
    );
    let pet = renderer.paint(s.pose, SCALE);
    img.draw_pixmap(
        (s.x - art::FOOT_X * SCALE).round() as i32,
        (s.y - art::FOOT_Y * SCALE).round() as i32,
        pet.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
    img
}
fn delta(prev: &[u8], now: &[u8]) -> gif::Frame<'static> {
    let (mut x0, mut y0, mut x1, mut y1) = (WIDTH, HEIGHT, 0, 0);
    for (i, &n) in now.iter().enumerate() {
        if prev[i] == n {
            continue;
        }
        let (x, y) = (i % WIDTH, i / WIDTH);
        x0 = x.min(x0);
        x1 = x.max(x1);
        y0 = y.min(y0);
        y1 = y.max(y1);
    }
    if x0 > x1 {
        x0 = 0;
        y0 = 0;
    }
    let mut data = Vec::with_capacity((x1 - x0 + 1) * (y1 - y0 + 1));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let i = y * WIDTH + x;
            data.push(if prev[i] == now[i] { 0 } else { now[i] });
        }
    }
    gif::Frame {
        left: x0 as u16,
        top: y0 as u16,
        width: (x1 - x0 + 1) as u16,
        height: (y1 - y0 + 1) as u16,
        delay: (100 / FPS) as u16,
        transparent: Some(0),
        dispose: gif::DisposalMethod::Keep,
        buffer: Cow::Owned(data),
        ..Default::default()
    }
}
fn main() {
    std::fs::create_dir_all("docs/media").unwrap();
    std::fs::create_dir_all(".qa").unwrap();
    // Choose a deterministic physics seed whose natural jump ends where
    // the walk began. Never move the pet artificially to close the loop.
    let seed = (1..1500)
        .find(|&seed| {
            let f = sequence(seed, false);
            (f[0].x - f[FRAMES - 1].x).abs() < 0.4
        })
        .expect("a matching take");
    let frames = sequence(seed, true);
    let bg = background();
    let mut renderer = Renderer::default();
    let mut samples = palette::Samples::new();
    for &s in frames.iter().step_by(8) {
        samples.learn(&compose(&bg, &mut renderer, s));
    }
    let mut pal = samples.finish();
    let mut previous = vec![0; WIDTH * HEIGHT];
    {
        let mut enc = gif::Encoder::new(
            BufWriter::new(File::create(DEST).unwrap()),
            WIDTH as u16,
            HEIGHT as u16,
            &pal.rgb,
        )
        .unwrap();
        enc.set_repeat(gif::Repeat::Infinite).unwrap();
        for (i, &s) in frames.iter().enumerate() {
            let img = compose(&bg, &mut renderer, s);
            if [0, 42, 97, 133, 185, 253, 315].contains(&i) {
                img.save_png(format!(".qa/take-{i}.png")).unwrap();
            }
            let now = pal.encode(&img);
            enc.write_frame(&delta(&previous, &now)).unwrap();
            previous = now;
        }
    }
    let mut check = gif::DecodeOptions::new()
        .read_info(File::open(DEST).unwrap())
        .unwrap();
    let mut count = 0;
    let mut restored = vec![0u8; WIDTH * HEIGHT];
    while let Some(f) = check.read_next_frame().unwrap() {
        for (i, &color) in f.buffer.iter().enumerate() {
            if Some(color) == f.transparent {
                continue;
            }
            let x = f.left as usize + i % f.width as usize;
            let y = f.top as usize + i / f.width as usize;
            restored[y * WIDTH + x] = color;
        }
        if count == 133 {
            let mut preview = bg.clone();
            for (pixel, &idx) in preview
                .data_mut()
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(&restored)
            {
                let i = idx as usize * 3;
                pixel[..3].copy_from_slice(&pal.rgb[i..i + 3]);
            }
            preview.save_png(".qa/decoded.png").unwrap();
        }
        count += 1;
    }
    assert_eq!(count, FRAMES);
    assert_eq!(restored, previous);
    println!(
        "{} frames at {} fps, seed {}, {} bytes, loop travel {:.3} px",
        count,
        FPS,
        seed,
        Path::new(DEST).metadata().unwrap().len(),
        frames[0].x - frames[FRAMES - 1].x
    );
}
