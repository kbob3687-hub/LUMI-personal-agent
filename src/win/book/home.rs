use super::*;

fn meter(p: &mut Paper<'_, '_>, title: &str, value: f32, y: f32, color: Hue) {
    p.line([X, y, 60., 24.], title, 14., false, INK);
    p.label(
        [X + 199., y, 55., 24.],
        format!("{:.0}%", value * 100.),
        14.,
        true,
        INK,
        SINGLE | DT_RIGHT,
    );
    p.block([X + 67., y + 8., 131., 8.], 4., 0xe6e7f1);
    let w = value * 131.;
    if w > 0.5 {
        p.block([X + 67., y + 8., w, 8.], 4., color);
    }
}
pub fn draw(p: &mut Paper<'_, '_>, v: &View<'_>) {
    let life = &v.data.life;
    let a = v.world.act();
    lumi::sky::landscape(&mut p.c, v.time.hour, true);
    // The moving portrait is composited independently over this sky.
    let greeting = match v.time.hour {
        5..=10 => "早呀，太阳出来了",
        11..=13 => "午安，歇一小会儿",
        14..=17 => "下午好，来坐坐吧",
        18..=22 => "晚上好，小灯亮了",
        _ => "夜深了，我还在",
    };
    p.line(
        [X + 3., 31., 243., 22.],
        format!(
            "{:02}:{:02}    {}  ·  {}",
            v.time.hour,
            v.time.minute,
            if v.time.weekend {
                "周末"
            } else {
                "工作日"
            },
            if v.data.options.quiet {
                "安静陪伴"
            } else {
                "自由活动"
            }
        ),
        13.,
        false,
        0xe0e4ff,
    );
    p.line([X + 2., 58., 348., 48.], greeting, 29., true, 0xfff8e6);
    p.line(
        [X + 4., 112., 325., 27.],
        format!("LUMI 在{}，{}。", a.label(), life.mood(a)),
        15.,
        false,
        0xf3f1ff,
    );
    p.button(
        [X + 3., 172., 86., 39.],
        Op::Play(if a == Act::Sleep {
            Act::Stretch
        } else {
            Act::Pet
        }),
        if a == Act::Sleep {
            "叫醒它"
        } else {
            "摸摸头"
        },
        Style::White,
    );
    p.button(
        [X + 100., 172., 90., 39.],
        Op::Play(Act::Snack),
        "喂饼干",
        Style::Glass,
    );
    p.button(
        [X + 201., 172., 86., 39.],
        Op::Play(Act::Hunt),
        "追萤火",
        Style::Glass,
    );

    p.line([X, 281., 266., 30.], "今天的 LUMI", 18., true, INK);
    p.line(
        [X, 315., 282., 25.],
        format!("{}  ·  {}", life.stage_name(), life.nature()),
        14.,
        false,
        MUTED,
    );
    meter(p, "精力", life.energy, 354., 0x27a092);
    meter(p, "愉悦", life.joy, 388., 0xe58777);
    meter(p, "好奇", life.curiosity, 422., 0x7976cf);
    meter(p, "亲密", life.affection, 456., 0xe3ab53);
    p.c.fill(&star(X + 8., 508., 8., 9.), 0xe6a138);
    p.line(
        [X + 22., 495., 247., 26.],
        format!(
            "{} 点星光  ·  已陪伴 {}",
            life.light,
            elapsed(life.awake_seconds)
        ),
        13.,
        false,
        MUTED,
    );

    let q = 486.;
    p.c.stroke(&path(q - 14., 289.).l(q - 14., 516.).end(), 0xe0e3ef, 1.);
    p.line([q + 7., 281., 167., 30.], "它在想什么", 18., true, INK);
    p.button(
        [END - 88., 281., 88., 30.],
        Op::Log,
        "查看记录",
        Style::Quiet,
    );
    for (i, d) in v.world.mind.log.iter().take(3).enumerate() {
        let y = 327. + i as f32 * 64.;
        if i + 1 < v.world.mind.log.len().min(3) {
            p.c.stroke(
                &path(q + 14., y + 10.).l(q + 14., y + 74.).end(),
                0xd9dcee,
                1.4,
            );
        }
        p.c.art(
            &oval(q + 14., y + 10., 4., 4.),
            if i == 0 { ACCENT } else { WHITE },
            ACCENT,
            1.5,
        );
        p.line(
            [q + 30., y - 3., 282., 23.],
            d.act.label(),
            14.,
            true,
            if i == 0 { ACCENT } else { INK },
        );
        p.line([q + 30., y + 19., 302., 23.], d.reason, 13., false, MUTED);
    }
    let active = v.data.learning.access().active();
    p.divider(535.);
    if active {
        p.line(
            [X, 546., 205., 33.],
            "现在更喜欢哪种陪伴？",
            14.,
            false,
            MUTED,
        );
        p.button(
            [X + 210., 546., 96., 32.],
            Op::More(true),
            "多来陪我",
            Style::Light,
        );
        p.button(
            [X + 318., 546., 98., 32.],
            Op::More(false),
            "安静一些",
            Style::Plain,
        );
    } else {
        p.line(
            [X, 545., 408., 34.],
            "轻点聊天，拖到左右边缘歇脚，右键看菜单。",
            13.,
            false,
            MUTED,
        );
    }
    p.switch(
        678.,
        543.,
        139.,
        "安静陪伴",
        Switch::Quiet,
        v.data.options.quiet,
    );
}
fn elapsed(s: f64) -> String {
    if s < 60. {
        "不到 1 分钟".into()
    } else if s < 3600. {
        format!("{} 分钟", (s / 60.) as u64)
    } else if s < 86400. {
        format!("{:.1} 小时", s / 3600.)
    } else {
        format!(
            "{} 天 {} 小时",
            (s / 86400.) as u64,
            (s / 3600.) as u64 % 24
        )
    }
}
pub fn log(p: &mut Paper<'_, '_>, v: &View<'_>) {
    p.heading(
        "最近的决定",
        &v.world
            .mind
            .planned()
            .map(|next| {
                format!(
                    "打算接着{}。下面是本次运行的最近 9 个动作。",
                    next.act.label()
                )
            })
            .unwrap_or_else(|| "只保留本次运行的最近 9 个动作。最上面是当前动作。".into()),
    );
    p.button(
        [END - 88., 29., 88., 34.],
        Op::Log,
        "返回小屋",
        Style::Plain,
    );
    for (i, d) in v.world.mind.log.iter().enumerate() {
        let y = 118. + i as f32 * 49.;
        p.c.dot(X + 7., y + 19., 4., if i == 0 { ACCENT } else { 0xb8b9d6 });
        p.line([X + 22., y, 136., 38.], d.act.label(), 14., true, INK);
        p.line([X + 151., y, 465., 38.], d.reason, 14., false, MUTED);
        if i < 8 {
            p.divider(y + 44.);
        }
    }
}
