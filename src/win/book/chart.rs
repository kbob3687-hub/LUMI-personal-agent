//! A little night-sky storybook. Every point is keyboard reachable.
use super::*;
use lumi::{
    atlas::CHAPTERS,
    motion::{Animator, Signal},
    sky::pine,
};

const POINTS: [(f32, f32); 8] = [
    (225., 202.),
    (306., 146.),
    (383., 190.),
    (460., 120.),
    (540., 169.),
    (623., 129.),
    (701., 207.),
    (786., 158.),
];

fn sky(s: &mut Canvas<'_>) {
    s.fill(
        &round(165., 0., 683., 327., 0.),
        linear(0., 0., 0., 321., [0x191d4b, 0x3a407d, 0x8c7fba, 0xf4ac8e]),
    );
    s.haze(698., 202., 215., 135., 0xf88d8a, 0.27);
    s.haze(268., 183., 130., 132., 0x658dec, 0.25);
    for i in 0..181 {
        let x = 170. + ((149 * i + 29) % 674) as f32;
        let y = 5. + ((47 * i + ((i % 11) * 23)) % 307) as f32;
        if (x < 422. && y < 100.) || ((482.0..648.).contains(&x) && (22.0..75.).contains(&y)) {
            continue;
        }
        let r = 0.45 + ((i * 29) % 17) as f32 * 0.052;
        if i % 23 == 0 {
            s.haze(x, y, 8., 8., 0xfde1ab, 0.36);
            s.fill(&star(x, y, 3.7, 4.3), 0xfff2cb);
        } else {
            s.dot(x, y, r, alpha(0xfff4de, 0.37 + (i % 7) as f32 * 0.09));
        }
    }
    s.haze(713., 63., 69., 68., 0xffdea1, 0.41);
    s.fill(
        &path(722., 39.)
            .c(695., 34., 676., 72., 705., 86.)
            .q(730., 95., 740., 72.)
            .c(712., 82., 698., 53., 722., 39.)
            .z(),
        linear(708., 39., 708., 88., [0xfff9d2, 0xffcf8d]),
    );
    s.fill(
        &path(647., 79.)
            .q(664., 73., 681., 76.)
            .q(696., 70., 706., 76.)
            .q(721., 75., 733., 80.)
            .l(648., 81.)
            .z(),
        alpha(0xffdfa6, 0.38),
    );
    s.fill(
        &path(165., 286.)
            .l(222., 260.)
            .l(284., 281.)
            .l(357., 243.)
            .l(424., 270.)
            .l(544., 222.)
            .l(596., 246.)
            .l(616., 238.)
            .l(702., 284.)
            .l(787., 234.)
            .l(848., 261.)
            .l(848., 327.)
            .l(165., 327.)
            .z(),
        linear(454., 231., 446., 323., [0x67629a, 0x464681]),
    );
    for i in 0..48 {
        let x = 166. + ((i * 151) % 682) as f32;
        let y = 299. + (x / 61.).cos() * 12.;
        pine(s, x, y, 12. + (i * 197 % 31) as f32, 0x3d4176);
    }
    s.fill(
        &path(165., 283.)
            .q(224., 268., 340., 297.)
            .q(432., 322., 516., 298.)
            .q(633., 268., 691., 289.)
            .q(794., 308., 848., 258.)
            .l(848., 327.)
            .l(165., 327.)
            .z(),
        0x2d315e,
    );
    for (x, h) in [
        (172., 75.),
        (194., 43.),
        (570., 57.),
        (590., 41.),
        (808., 62.),
        (842., 103.),
    ] {
        pine(s, x, 298., h, 0x292e5d);
    }
    s.fill(
        &path(165., 305.)
            .c(282., 262., 365., 331., 514., 303.)
            .q(674., 278., 740., 307.)
            .q(799., 293., 848., 283.)
            .l(848., 327.)
            .l(165., 327.)
            .z(),
        linear(280., 294., 800., 327., [0x1e2448, 0x3b3868]),
    );
    for i in 0..27 {
        let x = 179. + ((i * 77 + 183) % 652) as f32;
        let y = 301. + ((i * 81 + 13) % 22) as f32;
        let r = 0.8 + (i % 5) as f32 * 0.21;
        s.haze(x, y, 5. * r, 5. * r, 0xffb555, 0.36);
        s.dot(x, y, r, 0xffdd84);
    }
}

pub fn draw(p: &mut Paper<'_, '_>, v: &View<'_>) {
    if let Some(i) = v.ui.letter {
        letters::draw(p, v, i);
        return;
    }
    let life = &v.data.life;
    let a = &life.atlas;
    let active =
        v.ui.chapter
            .unwrap_or_else(|| a.latest(life.light))
            .min(CHAPTERS.len() - 1);
    sky(&mut p.c);
    let received = lumi::letters::latest(life.awake_seconds);
    p.button(
        [491., 30., 148., 37.],
        Op::Letter(Some(received)),
        format!(
            "时光来信   {} / {}",
            received + 1,
            lumi::letters::LETTERS.len()
        ),
        Style::Glass,
    );
    p.line([X, 21., 380., 42.], "尾巴里的星图", 26., true, 0xfff8e3);
    p.line(
        [X + 1., 65., 419., 25.],
        format!(
            "已点亮 {} / 8    选一颗星，翻开它的故事。",
            a.total(life.light)
        ),
        14.,
        false,
        0xdfe2ff,
    );
    for (i, pair) in POINTS.windows(2).enumerate() {
        let [(x, y), (u, w)] = [pair[0], pair[1]];
        let bright = a.discovered(i, life.light) && a.discovered(i + 1, life.light);
        let (cx, cy) = (
            (x + u) * 0.5,
            (y + w) * 0.5 + (if i % 2 == 0 { 14. } else { -12. }),
        );
        p.c.stroke(
            &path(x, y).q(cx, cy, u, w).end(),
            alpha(
                if bright { 0xffdd87 } else { 0xddd7ff },
                if bright { 0.83 } else { 0.41 },
            ),
            if bright { 1.7 } else { 1.1 },
        );
        p.c.dot(
            (x + 2. * cx + u) * 0.25,
            (y + 2. * cy + w) * 0.25,
            1.9,
            if bright { 0xffdb8a } else { 0xc7c2f6 },
        );
    }
    for (i, (x, y)) in POINTS.into_iter().enumerate() {
        let entry = &CHAPTERS[i];
        let bright = a.discovered(i, life.light);
        let op = Op::Chapter(i);
        let selected = active == i;
        let hot = p.state.hover == Some(op);
        let tone = if bright { 0xffdc86 } else { 0xd0d7fc };
        if selected || hot {
            p.c.haze(x, y, 38., 38., tone, 0.37);
            p.c.stroke(&oval(x, y, 19., 19.), alpha(tone, 0.86), 1.2);
        }
        p.c.haze(x, y, 20., 20., tone, if bright { 0.67 } else { 0.25 });
        if bright {
            p.c.art(&star(x, y, 11.4, 14.2), 0xfff9d0, 0xffc35b, 1.7);
            p.c.fill(&star(x + 11., y - 9., 3., 4.), 0xffe7aa);
        } else {
            p.c.art(&star(x, y, 7.4, 9.2), 0x7774ac, tone, 1.65);
        }
        p.label(
            [x - 34., y + 20., 68., 24.],
            entry.title,
            13.,
            selected,
            if selected || bright {
                0xfff6c7
            } else {
                0xe7e6fe
            },
            SINGLE | DT_CENTER,
        );
        p.hit([x - 33., y - 21., 66., 66.], op);
    }
    let chapter = &CHAPTERS[active];
    let lit = a.discovered(active, life.light);
    let n = a.progress(active, life.light);
    let portrait = chapter.portrait;
    let mut rig = Animator::new(177);
    let mut pose = Pose::default();
    let t = if portrait == Act::Hunt { 2.36 } else { 1.31 };
    for j in 1..=23 {
        let time = t * j as f32 / 23.;
        pose = rig.frame(
            Signal {
                act: portrait,
                time,
                age: time,
                vx: if portrait == Act::Walk { -145. } else { 0. },
                stars: life.stage(),
                pin: life.pin.visible(life.awake_seconds),
                ..Default::default()
            },
            t / 23.,
        );
    }
    p.c.dot(
        292.,
        455.,
        88.,
        linear(240., 373., 421., 530., [0xe0e3ff, 0xebe8fa, 0xffedda]),
    );
    for (x, y, r) in [
        (204., 439., 6.),
        (216., 418., 3.),
        (350., 386., 7.),
        (367., 403., 3.8),
        (370., 517., 4.6),
    ] {
        p.c.fill(&star(x, y, r, 1.25 * r), 0xe4a445);
    }
    art::draw(&mut p.c, pose, 279., 535., 0.603);
    p.line(
        [408., 352., 408., 24.],
        format!(
            "第 {:02} 页    {}    ·    {}",
            active + 1,
            chapter.title,
            if lit { "已点亮" } else { "等待发现" }
        ),
        13.,
        true,
        if lit { JADE } else { MUTED },
    );
    p.line([408., 384., 410., 36.], chapter.subtitle, 21., true, INK);
    let text = if lit {
        chapter.story.to_owned()
    } else {
        let glimpse = chapter.story.split('。').next().unwrap_or("");
        format!(
            "「{glimpse}……」\n\n{}后，LUMI 会点亮这段故事。",
            chapter.hint
        )
    };
    p.wrap([409., 430., 404., 82.], text, 14., false, INK);
    p.line(
        [409., 524., 257., 37.],
        format!(
            "{}    {} / {}",
            chapter.hint,
            n.min(chapter.goal),
            chapter.goal
        ),
        13.,
        false,
        MUTED,
    );
    p.button(
        [END - 132., 524., 132., 37.],
        Op::Play(chapter.activity),
        chapter.invitation,
        Style::Light,
    );
}
