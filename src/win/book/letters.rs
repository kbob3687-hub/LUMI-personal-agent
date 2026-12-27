//! Collectible illustrated letters. Opening one never consults chat, notes,
//! application statistics, today's date or time away from the computer.
use super::*;
use lumi::{
    art::{pin, postcard},
    letters::{LETTERS, Pin, latest},
};

const INK_BLUE: Hue = 0x3c4963;
const FOLD: Hue = 0xebdec8;
const POST: Hue = 0xab5348;

fn stamp(s: &mut Canvas<'_>, n: u8, open: bool) {
    s.at(local(767., 158., 8., 1., 1.), |s| {
        s.art(&round(-26., -29., 52., 58., 1.5), 0xfffcf1, 0xd3ac78, 1.);
        for d in [-1., 1.] {
            for i in 0..8 {
                s.dot(26. * d, i as f32 * 7. - 24., 1.8, 0xfffaee);
            }
            for i in 0..7 {
                s.dot(i as f32 * 7. - 21., 29. * d, 1.8, 0xfffaee);
            }
        }
        s.art(&round(-21., -24., 42., 48., 1.5), 0xe0e9de, 0x91b6b0, 1.);
        s.stroke(&round(-18., -21., 36., 42., 1.), 0xfffce3, 1.);
        if open {
            s.at(local(0., 0., 0., 0.88, 0.88), |s| pin::draw(s, n));
        } else {
            s.fill(&star(0., 0., 11., 14.), 0x89a9a7);
        }
    });
    for i in 0..3 {
        let y = 163. + 4.2 * i as f32;
        s.stroke(
            &path(708., y)
                .c(719., y - 7., 728., y + 6., 741., y)
                .q(748., y - 3., 754., y - 1.)
                .end(),
            alpha(0xb46e52, 0.58),
            1.2,
        );
    }
}
fn paw(s: &mut Canvas<'_>, x: f32, y: f32, r: f32) {
    s.at(local(x, y, 18., r, r), |s| {
        s.fill(
            &path(-10., 6.)
                .c(-12., -1., -4., -7., 0., -7.)
                .c(7., -7., 15., 4., 9., 8.)
                .q(7., 11., 1., 9.)
                .q(-8., 12., -10., 6.)
                .z(),
            0xb66458,
        );
        for (x, y, a) in [
            (-13., -4., -35.),
            (-5., -12., -14.),
            (5., -12., 14.),
            (13., -4., 35.),
        ] {
            s.at(local(x, y, a, 1., 1.), |s| {
                s.fill(&oval(0., 0., 3.4, 4.6), 0xb66458)
            });
        }
    });
}

fn paper(s: &mut Canvas<'_>) {
    s.fill(
        &round(X + 1., 108., W + 1., 334., 13.),
        alpha(0x433559, 0.075),
    );
    s.art(
        &round(X, 104., W, 334., 12.),
        linear(X, 104., END, 430., [0xfffdf5, 0xfffaee, 0xfff4e1]),
        0xe5d9c0,
        1.,
    );
    // The centre crease and stitch holes are deliberately off the text area.
    s.stroke(&path(467., 113.).l(467., 426.).end(), FOLD, 1.2);
    for j in 0..24 {
        s.dot(467., 120. + j as f32 * 13., 1.75, 0xf7f8fd);
    }
    for i in 0..4 {
        let y = 237. + 31. * i as f32;
        s.stroke(&path(487., y).l(794., y).end(), alpha(0x937b61, 0.17), 0.9);
    }
    for j in 0..16 {
        let x = 483. + j as f32 * 20.;
        s.fill(
            &path(x, 421.)
                .l(x + 10., 421.)
                .l(x + 16., 412.)
                .l(x + 6., 412.)
                .z(),
            alpha(if j % 2 == 0 { 0xca6959 } else { 0x6983ac }, 0.68),
        );
    }
}

pub(super) fn draw(p: &mut Paper<'_, '_>, v: &View<'_>, selection: usize) {
    let life = &v.data.life;
    let index = selection.min(LETTERS.len() - 1);
    let last = latest(life.awake_seconds);
    let open = index <= last;
    let letter = &LETTERS[index];
    p.line([X, 18., 356., 38.], "时光来信", 25., true, INK);
    p.line(
        [X, 62., 488., 24.],
        format!(
            "已收到 {} / {} 封    ·    累计陪伴时长会带来新的信。",
            last + 1,
            LETTERS.len()
        ),
        14.,
        false,
        MUTED,
    );
    p.button(
        [END - 108., 28., 108., 37.],
        Op::Letter(None),
        "返回星图",
        Style::Plain,
    );
    paper(&mut p.c);
    let scale = p.c.matrix.sx;
    let scene = postcard::illustration(index, scale, open);
    p.c.image.draw_pixmap(
        (208. * scale).round() as i32,
        (117. * scale).round() as i32,
        scene.as_ref(),
        &tiny_skia::PixmapPaint::default(),
        tiny_skia::Transform::identity(),
        None,
    );
    p.c.stroke(
        &round(208., 117., postcard::W, postcard::H, 0.),
        alpha(0x413c60, 0.18),
        1.,
    );
    stamp(&mut p.c, index as u8, open);
    let when = if index == 0 {
        String::from("初次见面")
    } else {
        format!("相伴 {} 小时", letter.hours)
    };
    p.line(
        [487., 126., 213., 25.],
        format!("第 {:02} 封   ·   {when}", index + 1),
        13.,
        true,
        POST,
    );
    p.line(
        [486., 155., 221., 37.],
        if open {
            letter.title
        } else {
            "一封在路上的信"
        },
        21.,
        true,
        INK_BLUE,
    );
    if open {
        for (i, line) in letter.message.lines().enumerate() {
            p.line(
                [487., 207. + i as f32 * 31., 309., 30.],
                line,
                15.,
                false,
                INK_BLUE,
            );
        }
        p.line([646., 355., 113., 32.], "写信的  LUMI", 15., true, INK_BLUE);
        paw(&mut p.c, 775., 372., 0.75);
    } else {
        p.line(
            [487., 207., 309., 30.],
            "我还在为它选一张好看的邮票。",
            15.,
            false,
            INK_BLUE,
        );
        p.line(
            [487., 238., 309., 30.],
            "一起坐着、看书或睡觉都算数，",
            15.,
            false,
            INK_BLUE,
        );
        p.line(
            [487., 269., 309., 30.],
            "下次见面，从这里继续。",
            15.,
            false,
            INK_BLUE,
        );
        let minutes = (life.awake_seconds / 60.) as u32;
        let elapsed = match minutes {
            0 => String::from("不到 1 分钟"),
            1..60 => format!("{minutes} 分钟"),
            _ if minutes.is_multiple_of(60) => format!("{} 小时", minutes / 60),
            _ => format!("{} 小时 {} 分", minutes / 60, minutes % 60),
        };
        p.line(
            [487., 348., 296., 30.],
            format!("已相伴 {elapsed} / {} 小时", letter.hours),
            13.,
            true,
            POST,
        );
        p.block([487., 383., 298., 5.], 2.5, 0xece1ca);
        let progress = life.awake_seconds / (3600. * f64::from(letter.hours));
        if progress > 0.01 {
            p.block([487., 383., 298. * progress as f32, 5.], 2.5, 0xc9785d);
        }
    }

    let interval = W / LETTERS.len() as f32;
    let active = life.pin.visible(life.awake_seconds);
    for i in 0..LETTERS.len() {
        let x = X + (i as f32 + 0.5) * interval;
        let y = 476.;
        let op = Op::Letter(Some(i));
        if i == index || p.state.hover == Some(op) {
            p.c.art(
                &round(x - 22., y - 22., 44., 44., 12.),
                if i == index { 0xffefda } else { 0xeaeafb },
                if i == index { 0xe1a35b } else { 0xdbd9f7 },
                1.3,
            );
        }
        if i <= last {
            p.c.at(local(x, y, 0., 0.79, 0.79), |s| pin::draw(s, i as u8));
            if active == Some(i as u8) {
                p.c.dot(x, 504., 2.6, JADE);
            }
        } else {
            let color = if i == index { 0x945335 } else { 0x8990ad };
            p.c.stroke(&round(x - 13., y - 9., 26., 18., 3.), color, 1.75);
            p.c.stroke(
                &path(x - 12., y - 7.).l(x, y + 1.).l(x + 12., y - 7.).end(),
                color,
                1.6,
            );
            p.c.dot(x, y + 1., 3.1, color);
        }
        p.hit([x - 23., y - 23., 46., 46.], op);
    }
    p.divider(514.);
    let pin_name = active.map_or("只留铃铛", |k| LETTERS[usize::from(k)].pin);
    let mode = if life.pin == Pin::Auto {
        "随信更换"
    } else {
        "当前围巾"
    };
    p.line(
        [X, 530., 228., 38.],
        format!("{mode}   ·   {pin_name}"),
        14.,
        true,
        INK,
    );
    let selected = Pin::Keep(index as u8);
    if open {
        p.button(
            [430., 530., 124., 38.],
            Op::Wear(selected),
            if life.pin == selected {
                format!("已固定{}", letter.pin)
            } else {
                format!("戴上{}", letter.pin)
            },
            if life.pin == selected {
                Style::Light
            } else {
                Style::Primary
            },
        );
    }
    for (x, w, choice, text) in [
        (565., 119., Pin::Auto, "随信更换"),
        (695., 123., Pin::Plain, "只留铃铛"),
    ] {
        p.button(
            [x, 530., w, 38.],
            Op::Wear(choice),
            text,
            if life.pin == choice {
                Style::Light
            } else {
                Style::Plain
            },
        );
    }
}
