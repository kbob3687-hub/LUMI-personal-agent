use super::*;
use lumi::learning::band_label;

pub(super) fn transcript(messages: &[Message]) -> Vec<(String, bool, bool)> {
    // The native control handles IME and editing. Responses are inert text.
    // Keep conservative line widths for Latin/CJK mixed text.
    let mut lines = Vec::new();
    for m in messages {
        lines.push((m.name.clone(), m.user, true));
        let mut line = String::new();
        let mut width = 0;
        for ch in m.text.chars().take(4000) {
            let step = if ch.is_ascii() {
                if "ilI. ,!'".contains(ch) {
                    5
                } else if "MW@%".contains(ch) {
                    15
                } else {
                    9
                }
            } else {
                16
            };
            if width + step > 516 || ch == '\n' {
                lines.push((std::mem::take(&mut line), m.user, false));
                width = 0;
            }
            if ch != '\n' {
                line.push(ch);
                width += step;
            }
        }
        if !line.is_empty() {
            lines.push((line, m.user, false));
        }
    }
    lines
}

pub(super) fn chat(p: &mut Paper<'_, '_>, v: &View<'_>) {
    let u = v.ui;
    p.heading(
        "和 LUMI 聊天",
        match u.mode {
            Mode::Offline => "离线短句互动。聊天不写入磁盘，只有「记住…」会写进本机记忆册。",
            Mode::Local if u.context.enabled() => {
                "本机连续对话已开启。只附带开启后的最近几轮问答，记忆和行为数据不会附带。"
            }
            Mode::Local => "只把当前这一条消息发给已连接的本机服务。记忆和行为数据不会附带。",
            Mode::Cloud => "每条消息发送前都要再次确认。不会附带历史、记忆、应用或桌面信息。",
        },
    );
    p.button(
        [END - 225., 27., 114., 35.],
        Op::Go(Page::Models),
        u.mode.name(),
        Style::Light,
    );
    p.button(
        [END - 101., 27., 101., 35.],
        Op::ClearChat,
        "清空对话",
        Style::Plain,
    );
    if u.messages.is_empty() {
        p.c.haze(507., 206., 128., 91., 0xb7b4ff, 0.27);
        let icon = Pose {
            head_roll: -7.,
            energy: 0.89,
            ..Default::default()
        };
        p.c.at(local(507., 218., 0., 0.59, 0.59), |s| {
            art::badge(s, icon, 0., 0.)
        });
        p.label(
            [X, 273., W, 40.],
            "小灯亮着，我在听。",
            22.,
            true,
            INK,
            SINGLE | DT_CENTER,
        );
        p.label(
            [X, 320., W, 31.],
            match u.mode {
                Mode::Offline => "可以叫我讲个故事，或者说「记住 我喜欢看星星」。",
                Mode::Local => "本机模型已连接到你指定的地址，点击发送才会发起请求。",
                Mode::Cloud => "云端授权仅在本次运行有效。你可以随时断开。",
            },
            14.,
            false,
            MUTED,
            SINGLE | DT_CENTER,
        );
        if u.mode == Mode::Offline {
            for (i, text) in ["讲个故事", "今天有点累", "一起玩吧"]
                .into_iter()
                .enumerate()
            {
                p.button(
                    [306. + i as f32 * 140., 383., 123., 38.],
                    Op::Prompt(text),
                    text,
                    Style::Plain,
                );
            }
        }
    } else {
        let rows = transcript(&u.messages);
        let skip = u.scroll.min(rows.len().saturating_sub(14));
        let end = rows.len() - skip;
        let start = end.saturating_sub(14);
        p.block([X, 121., W, 338.], 16., WHITE);
        for (i, (text, user, title)) in rows[start..end].iter().enumerate() {
            let y = 133. + i as f32 * 22.;
            let color = if *title {
                if *user { JADE } else { ACCENT }
            } else {
                INK
            };
            if *title {
                p.c.dot(X + 24., y + 12., 3., color);
            }
            p.line(
                [X + 36., y, W - 57., 23.],
                text,
                if *title { 13. } else { 15. },
                *title,
                color,
            );
        }
        if rows.len() > 14 {
            p.block([END - 9., 137., 3., 305.], 1.5, 0xe2e5f4);
            let n = rows.len() as f32;
            let h = (305. * 14. / n).max(18.);
            p.block(
                [
                    END - 9.,
                    137. + (305. - h) * start as f32 / (n - 14.),
                    3.,
                    h,
                ],
                1.5,
                0x9ca1bf,
            );
            p.button([X, 465., 71., 29.], Op::Scroll(12), "往前", Style::Quiet);
            p.button(
                [X + 73., 465., 71., 29.],
                Op::Scroll(-12),
                "往后",
                Style::Quiet,
            );
            p.line(
                [X + 152., 464., 353., 31.],
                format!(
                    "第 {}–{} 行，共 {} 行，滚轮可翻阅",
                    start + 1,
                    end,
                    rows.len()
                ),
                12.,
                false,
                MUTED,
            );
        }
    }
    if u.waiting {
        p.line(
            [X, 511., 449., 38.],
            "等待模型回复…  取消后将丢弃尚未返回的回答。",
            14.,
            false,
            ACCENT,
        );
        p.button(
            [END - 91., 510., 91., 42.],
            Op::Cancel,
            "取消",
            Style::Plain,
        );
    } else {
        p.field(
            Entry::Chat,
            [X, 504., W - 111., 47.],
            "想和我说点什么？",
            "",
            1200,
        );
        p.button(
            [END - 100., 504., 100., 47.],
            Op::Chat,
            if u.mode == Mode::Cloud {
                "确认发送"
            } else {
                "发送"
            },
            Style::Primary,
        );
    }
    if u.mode == Mode::Local && !u.waiting {
        p.button(
            [END - 143., 557., 143., 29.],
            Op::LocalTurns,
            if u.context.enabled() {
                "关闭连续对话"
            } else {
                "开启连续对话"
            },
            Style::Quiet,
        );
    }
    let foot = if u.context.enabled() {
        format!(
            "连续对话    已保留 {} / 3 轮本机上文，断开或清空后自动关闭。",
            u.context.turns()
        )
    } else {
        "Enter 发送。只在本次运行中保留最近 40 条消息。".into()
    };
    p.line([X, 557., W - 153., 28.], foot, 12., false, MUTED);
}

pub(super) fn memory(p: &mut Paper<'_, '_>, v: &View<'_>) {
    let notes = v.data.notes.items();
    p.heading(
        "记忆册",
        "你亲手留下的话，只供离线回忆。记录由 Windows 当前用户的数据保护功能加密。",
    );
    p.field(
        Entry::Note,
        [X, 125., W - 113., 44.],
        "记下一句偏好或小事，最多 120 字",
        "",
        120,
    );
    p.button(
        [END - 100., 125., 100., 44.],
        Op::SaveNote,
        "记住",
        Style::Primary,
    );
    if notes.is_empty() {
        p.c.at(local(505., 297., 0., 2.5, 2.5), |s| {
            scenery::glyph(s, Page::Memory, 0., 0., ACCENT)
        });
        p.label(
            [X, 336., W, 40.],
            "第一页，留给你来写",
            20.,
            true,
            INK,
            SINGLE | DT_CENTER,
        );
        p.label(
            [X, 382., W, 26.],
            "比如「我喜欢下雨天读书」。离线聊天时可以问我还记不记得。",
            14.,
            false,
            MUTED,
            SINGLE | DT_CENTER,
        );
    } else {
        let max_page = (notes.len() - 1) / 3;
        let page = v.ui.note_page.min(max_page);
        for (i, note) in notes.iter().enumerate().skip(page * 3).take(3) {
            let y = 185. + (i % 3) as f32 * 105.;
            p.c.fill(&star(X + 9., y + 24., 6., 7.), 0xe4a33c);
            p.wrap([X + 27., y + 9., 507., 91.], note, 14., false, INK);
            p.button(
                [END - 64., y + 14., 64., 32.],
                Op::Erase(i),
                "忘记",
                Style::Quiet,
            );
            p.divider(y + 100.);
        }
        if page > 0 {
            p.button(
                [X, 514., 76., 30.],
                Op::NotePage(-1),
                "上一页",
                Style::Plain,
            );
        }
        if page < max_page {
            p.button(
                [X + 90., 514., 76., 30.],
                Op::NotePage(1),
                "下一页",
                Style::Plain,
            );
        }
        p.line(
            [X + 185., 514., 180., 31.],
            format!("第 {} / {} 页", page + 1, max_page + 1),
            13.,
            false,
            MUTED,
        );
        p.button(
            [END - 121., 515., 121., 32.],
            Op::ClearNotes,
            "清空记忆册",
            Style::Danger,
        );
    }
    p.line(
        [X, 551., W, 28.],
        format!(
            "已记录 {} / 32 条。应用习惯独立保存在「预测」中，可单独遗忘。",
            notes.len()
        ),
        13.,
        false,
        MUTED,
    );
}

fn onboarding(p: &mut Paper<'_, '_>, v: &View<'_>) {
    let learning = &v.data.learning;
    let edit = v.ui.editing_list;
    p.heading(
        if edit {
            "设置应用白名单"
        } else {
            "下一步会打开什么？"
        },
        if edit {
            "仅填写应用程序的文件名。保存前会列出范围，请确认后再授权。"
        } else {
            "行为学习默认关闭。关闭时不查询前台应用的进程名，也不会猜测你的习惯。"
        },
    );
    if !edit {
        p.block([X, 129., W, 133.], 18., 0xe9ebfb);
        p.line(
            [X + 23., 145., 405., 32.],
            "尚未授权，暂无预测成绩",
            18.,
            true,
            INK,
        );
        p.line(
            [X + 23., 182., 410., 25.],
            "先做猜测，看到下一次切换后再计分和更新。",
            14.,
            false,
            MUTED,
        );
        p.line(
            [X + 23., 209., 414., 25.],
            "真实命中率会与“最常用应用”基线一起显示。",
            14.,
            false,
            MUTED,
        );
        p.c.at(local(735., 217., 0., 0.59, 0.59), |s| {
            art::badge(
                s,
                Pose {
                    head_roll: 10.,
                    energy: 1.,
                    ..Default::default()
                },
                0.,
                0.,
            )
        });
        for (i, (name, description)) in [
            ("你来选范围", "只匹配你填写的 .exe 名称，未匹配时断开序列。"),
            (
                "只留本机统计",
                "用匿名编号累计次数与四小时时段，不保存原始时间线。",
            ),
            (
                "随时能停",
                "学习可以暂停或清空，不会自动打开应用或把结果发给模型。",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 293. + i as f32 * 52.;
            p.line([X, y, 134., 33.], name, 15., true, INK);
            p.line([X + 137., y, W - 137., 33.], description, 14., false, MUTED);
        }
        p.button(
            [X, 483., 160., 42.],
            Op::EditList,
            "设置白名单",
            Style::Primary,
        );
        p.line(
            [X + 181., 483., 426., 42.],
            "填写名单不会自动启用，仍需单独确认。",
            13.,
            false,
            MUTED,
        );
    } else {
        p.line(
            [X, 129., W, 30.],
            "程序名 · 用逗号隔开，2 至 12 个",
            15.,
            true,
            INK,
        );
        p.field(
            Entry::Names,
            [X, 167., W, 45.],
            "例如 code.exe, notepad.exe, calc.exe",
            learning.access().names().join(", "),
            1024,
        );
        p.wrap([X,227.,W,63.],"建议至少填写 4 个程序。有且只有两个时，排除当前程序后只剩一个候选，命中率不能反映学习质量。",14.,false,MUTED);
        p.line([X, 293., W, 29.], "启用后会做什么", 16., true, INK);
        p.wrap([X,329.,W,130.],"每秒用前台进程的映像名称匹配名单。路径仅瞬时用于取文件名。名称名单单独保存在加密配置中，统计仅用编号。停留约 2 秒才计入。\n不读屏幕、键盘内容、剪贴板、窗口标题、浏览记录或文件内容。不会把行为数据发给模型。更改名单将清除旧学习记录。",14.,false,MUTED);
        p.button(
            [X, 476., 170., 43.],
            Op::Authorize,
            "核对并授权",
            Style::Primary,
        );
        p.button(
            [X + 185., 476., 87., 43.],
            Op::CancelList,
            "取消",
            Style::Plain,
        );
    }
}
pub(super) fn prediction(p: &mut Paper<'_, '_>, v: &View<'_>) {
    let l = &v.data.learning;
    let access = l.access();
    if !access.configured() || v.ui.editing_list {
        return onboarding(p, v);
    }
    if v.ui.metrics {
        return metrics(p, v);
    }
    let active = access.active();
    let s = l.scores();
    let names = access.names();
    p.heading(
        if active {
            "下一次应用切换"
        } else {
            "学习已暂停"
        },
        &format!(
            "{} 个白名单应用，已观察 {} 次稳定进入，{} 次有效切换。{}",
            names.len(),
            s.events,
            s.switches,
            if names.len() == 2 {
                "仅两个应用时结果没有区分度。"
            } else {
                "名单外应用会断开序列。"
            }
        ),
    );
    p.button(
        [END - 108., 27., 108., 36.],
        if active { Op::Pause } else { Op::Authorize },
        if active {
            "暂停学习"
        } else {
            "恢复学习"
        },
        Style::Light,
    );
    p.block([X, 119., W, 115.], 15., 0xe9ebfa);
    if let Some(f) = l.forecast() {
        let (slot, weight) = f.ranked[0];
        let source = l.current().map(|i| names[i].as_str()).unwrap_or("未知");
        p.line(
            [X + 16., 130., 400., 23.],
            format!("上次停留在 {source}   ·   下一个可能是"),
            13.,
            false,
            MUTED,
        );
        p.line(
            [X + 16., 156., 388., 36.],
            format!("{}   {:.0}%", names[slot], weight * 100.),
            20.,
            true,
            INK,
        );
        p.line(
            [X + 16., 198., 568., 22.],
            {
                let alternatives = f
                    .ranked
                    .iter()
                    .skip(1)
                    .take(2)
                    .map(|&(j, p)| format!("{} {:.0}%", names[j], p * 100.))
                    .collect::<Vec<_>>()
                    .join("    ");
                if alternatives.is_empty() {
                    "只剩一个候选，无法衡量模型区分能力。".to_owned()
                } else {
                    format!("同来源约 {} 次    备选    {alternatives}", f.support)
                }
            },
            12.,
            false,
            MUTED,
        );
        if !f.voted {
            p.button(
                [END - 214., 153., 91., 34.],
                Op::Vote(true),
                "有帮助",
                Style::Plain,
            );
            p.button(
                [END - 110., 153., 91., 34.],
                Op::Vote(false),
                "不太对",
                Style::Plain,
            );
        } else {
            p.line(
                [END - 158., 152., 144., 34.],
                "已记录这次反馈",
                14.,
                true,
                JADE,
            );
        }
    } else {
        p.line(
            [X + 18., 136., W - 34., 36.],
            if !active {
                "暂停期间不会查询应用名称"
            } else if s.switches < 4 {
                "先熟悉几个切换习惯"
            } else {
                "等待两个白名单应用之间的切换"
            },
            18.,
            true,
            INK,
        );
        p.line(
            [X + 18., 181., W - 33., 26.],
            if active {
                "先积累 4 次有效切换。离开名单、暂停或关闭后，待验证的猜测会取消。"
            } else {
                "保留原有统计。恢复之前会再次显示白名单并确认。"
            },
            13.,
            false,
            MUTED,
        );
    }
    let pct = |n| {
        s.accuracy(n)
            .map(|v| format!("{v:.1}%"))
            .unwrap_or_else(|| "—".into())
    };
    let top3 = if names.len() <= 4 {
        "不适用".to_owned()
    } else {
        pct(s.top3)
    };
    for (i, (label, value)) in [
        ("已验证", s.scored.to_string()),
        ("首选命中", pct(s.top1)),
        ("前三命中", top3),
        ("常用基线", pct(s.baseline)),
    ]
    .into_iter()
    .enumerate()
    {
        let x = X + i as f32 * 158.;
        p.line([x, 254., 144., 25.], label, 13., false, MUTED);
        p.line([x, 279., 144., 34.], value, 22., true, INK);
    }
    let (good, total) = s.recent_count();
    p.line(
        [X, 321., W, 25.],
        format!(
            "首选命中 {} / {}   ·   近 {} 次命中 {} 次   ·   {} 次手动反馈",
            s.top1, s.scored, total, good, s.votes
        ),
        13.,
        false,
        MUTED,
    );
    let w = l.weights();
    p.line(
        [X, 349., W, 23.],
        format!(
            "权重    总频率 {:.0}%   近期 {:.0}%   时段 {:.0}%   一阶 {:.0}%   二阶 {:.0}%",
            w[0] * 100.,
            w[1] * 100.,
            w[2] * 100.,
            w[3] * 100.,
            w[4] * 100.
        ),
        13.,
        false,
        MUTED,
    );
    p.divider(388.);
    let b = v.time.band();
    let (yes, no) = l.attention(b);
    p.line(
        [X, 403., 330., 27.],
        format!("{}的陪伴偏好", band_label(b)),
        15.,
        true,
        INK,
    );
    p.line(
        [X, 434., W, 27.],
        if active && let Some(i) = l.current() {
            let (more, less) = l.slot_attention(b);
            format!(
                "本时段想陪伴 {yes} 次、安静 {no} 次。也计入刚才的 {}（{more} / {less}）。",
                names[i]
            )
        } else if active {
            format!("想要陪伴 {yes} 次，想安静 {no} 次。当前只按时段调整主动靠近的频率。")
        } else {
            "暂停时不使用或记录陪伴偏好。".into()
        },
        13.,
        false,
        MUTED,
    );
    if active {
        p.button(
            [END - 217., 399., 103., 32.],
            Op::More(true),
            "多来陪我",
            Style::Light,
        );
        p.button(
            [END - 101., 399., 101., 32.],
            Op::More(false),
            "安静一些",
            Style::Plain,
        );
    }
    p.divider(476.);
    p.button(
        [X, 493., 136., 37.],
        Op::EditList,
        "查看白名单",
        Style::Plain,
    );
    p.button(
        [X + 149., 493., 137., 37.],
        Op::Metrics,
        "评估明细",
        Style::Light,
    );
    p.button(
        [END - 137., 493., 137., 37.],
        Op::Forget,
        "清空学习记录",
        Style::Danger,
    );
    p.line(
        [X, 542., W, 30.],
        "先预测、再验证、最后学习。手动反馈不计作命中，前三指标至少需五个应用。",
        13.,
        false,
        MUTED,
    );
}

fn metrics(p: &mut Paper<'_, '_>, v: &View<'_>) {
    let l = &v.data.learning;
    let s = l.scores();
    p.heading(
        "这次猜得怎样？",
        "只计入之后被实际切换验证的首选。白名单以外的使用不计入。",
    );
    p.button(
        [END - 122., 26., 122., 37.],
        Op::Metrics,
        "返回预测",
        Style::Light,
    );
    let (hits, n) = s.recent_count();
    p.line(
        [X, 119., 405., 26.],
        format!("最近 {n} 次    命中 {hits} 次"),
        16.,
        true,
        INK,
    );
    for (i, (name, col)) in [
        ("猜中", 0x249e8f),
        ("未猜中", 0xdf876f),
        ("待验证", 0xdce0ee),
    ]
    .into_iter()
    .enumerate()
    {
        let x = END - 219. + 75. * i as f32;
        p.c.dot(x, 133., 4., col);
        p.line([x + 10., 119., 66., 27.], name, 12., false, MUTED);
    }
    let mut results = s.recent_results();
    for i in 0..30 {
        let col = match results.next() {
            Some(true) => 0x249e8f,
            Some(false) => 0xdf876f,
            None => 0xdce0ee,
        };
        p.block([X + i as f32 * 20.85, 161., 15.7, 17.], 4., col);
    }
    let chance = 100. / (l.access().names().len() - 1) as f64;
    let percent = |n| {
        s.accuracy(n)
            .map_or_else(|| "—".into(), |r| format!("{r:.1}%"))
    };
    p.line(
        [X, 189., W, 25.],
        format!(
            "累计 {} 次    首选 {}    常用基线 {}    均匀随机期望 {chance:.1}%",
            s.scored,
            percent(s.top1),
            percent(s.baseline)
        ),
        13.,
        false,
        MUTED,
    );
    p.divider(229.);
    p.line([X, 244., W, 27.], "给出的把握与实际命中", 16., true, INK);
    for (x, label) in [
        (0., "首选分数"),
        (119., "样本"),
        (204., "平均把握"),
        (405., "实际命中率"),
    ] {
        p.line([X + x, 280., 151., 24.], label, 13., false, MUTED);
    }
    for (i, r) in s.reliability.iter().enumerate() {
        let y = 310. + i as f32 * 36.;
        p.line(
            [X, y, 111., 27.],
            format!("{}–{}%", i * 20, i * 20 + 20),
            13.,
            false,
            INK,
        );
        p.line(
            [X + 119., y, 80., 27.],
            r.trials.to_string(),
            13.,
            false,
            INK,
        );
        for (x, value, col) in [
            (X + 204., r.rates().map(|v| v.0), 0x756ec8),
            (X + 405., r.rates().map(|v| v.1), 0x249e8f),
        ] {
            p.block([x, y + 10., 119., 7.], 3.5, 0xe4e7f2);
            let label = if let Some(fraction) = value {
                if fraction > 0. {
                    p.block([x, y + 10., 119. * fraction as f32, 7.], 3.5, col);
                }
                format!("{:.1}%", fraction * 100.)
            } else {
                "—".into()
            };
            p.line([x + 128., y, 68., 27.], label, 13., true, INK);
        }
    }
    p.divider(500.);
    let loss = s
        .mean_log_loss()
        .map_or_else(|| "—".into(), |l| format!("{l:.3}"));
    let error = s
        .calibration_error()
        .map_or_else(|| "—".into(), |e| format!("{:.1} 个百分点", e * 100.));
    p.line(
        [X, 511., W, 28.],
        format!("平均对数损失  {loss}       加权校准误差  {error}"),
        14.,
        true,
        INK,
    );
    p.line(
        [X, 543., W, 25.],
        "从左向右看最近的结果。损失和误差越小越好，样本较少的区间容易波动。",
        13.,
        false,
        MUTED,
    );
}
pub(super) fn models(p: &mut Paper<'_, '_>, v: &View<'_>) {
    let u = v.ui;
    p.heading(
        "对话模型",
        "每次启动都从离线开始。服务地址、密钥和授权只在这次运行中有效。",
    );
    if u.mode != Mode::Offline {
        p.line(
            [X, 137., W, 37.],
            format!("已选择{}", u.mode.name()),
            19.,
            true,
            INK,
        );
        p.wrap([X, 184., W, 72.], &u.connected, 14., false, MUTED);
        let mode_hint = if u.context.enabled() {
            "已授权本机连续对话。发送时附带最近最多 3 轮本机问答。可在聊天页关闭或清空。记忆册和应用数据不会附带，断开会丢弃上文。"
        } else {
            "点击发送时，LUMI 只传固定的角色说明、模型名和本次输入。不附带上文、记忆或使用记录。请了解服务方的数据处理方式。断开后将丢弃未返回的回答。"
        };
        p.wrap([X, 266., W, 100.], mode_hint, 15., false, INK);
        p.button(
            [X, 393., 122., 41.],
            Op::Go(Page::Chat),
            "去聊天",
            Style::Primary,
        );
        p.button(
            [X + 138., 393., 154., 41.],
            Op::Disconnect,
            "断开并回到离线",
            Style::Danger,
        );
        return;
    }
    for (i, mode) in [Mode::Offline, Mode::Local, Mode::Cloud]
        .into_iter()
        .enumerate()
    {
        p.button(
            [X + 147. * i as f32, 124., 133., 36.],
            Op::Mode(mode),
            mode.name(),
            if u.draft == mode {
                Style::Primary
            } else {
                Style::Plain
            },
        );
    }
    if u.draft == Mode::Offline {
        p.line(
            [X, 193., W, 34.],
            "不用密钥，也能好好陪你。",
            20.,
            true,
            INK,
        );
        p.wrap([X,243.,W,74.],"走路、午睡、长大、记住你写下的事，都由本机完成。离线聊天能回应一组常用短句，复杂对话可以接入兼容 Chat Completions 的服务。",15.,false,MUTED);
        for (i, (title, body)) in [
            (
                "本机模型",
                "只连接 127.0.0.1 的 HTTP 服务，需要先在本机启动模型。",
            ),
            (
                "云端模型",
                "只接受 HTTPS。单独授权，每次发送前再确认目标和内容。",
            ),
            (
                "不会自动发送",
                "不会读取 API 环境变量、测试连接、同步记忆或上传应用习惯。",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 324. + i as f32 * 52.;
            p.line([X, y, 138., 29.], title, 14., true, INK);
            p.line([X + 132., y, W - 132., 29.], body, 14., false, MUTED);
        }
        p.button(
            [X, 498., 122., 39.],
            Op::Go(Page::Chat),
            "离线聊天",
            Style::Primary,
        );
        return;
    }
    let cloud = u.draft == Mode::Cloud;
    p.line(
        [X, 179., W, 24.],
        "服务地址  ·  填写至 /v1 或完整 /chat/completions",
        14.,
        true,
        INK,
    );
    p.field(
        Entry::Endpoint,
        [X, 208., W, 41.],
        if cloud {
            "https://你的服务域名/v1"
        } else {
            "http://127.0.0.1:11434/v1"
        },
        if cloud {
            ""
        } else {
            "http://127.0.0.1:11434/v1"
        },
        300,
    );
    p.line([X, 261., W, 23.], "模型名", 14., true, INK);
    p.field(
        Entry::Model,
        [X, 289., W, 41.],
        "填写服务端提供的模型名",
        "",
        140,
    );
    p.line(
        [X, 343., W, 23.],
        "API 密钥  ·  无需验证的服务可以留空",
        14.,
        true,
        INK,
    );
    p.field(
        Entry::Key,
        [X, 370., W, 41.],
        "仅在本次运行内使用",
        "",
        1024,
    );
    p.wrap([X,428.,W,66.],if cloud{"授权后，只有手动确认的单条消息会发送到上面的服务。请先核对域名。服务方可能保留消息，请勿发送敏感资料。"}
        else{"LUMI 仅访问本机环回地址。请先确认本机模型服务本身不会转发消息。选择服务不会发送任何网络请求。"},14.,false,MUTED);
    p.button(
        [X, 510., 176., 42.],
        Op::Connect,
        if cloud {
            "核对并授权云端"
        } else {
            "使用本机服务"
        },
        Style::Primary,
    );
    p.button(
        [X + 194., 510., 100., 42.],
        Op::Mode(Mode::Offline),
        "取消",
        Style::Plain,
    );
}

pub(super) fn settings(p: &mut Paper<'_, '_>, v: &View<'_>) {
    let o = &v.data.options;
    p.heading(
        "桌面与隐私",
        "位置跟随当前显示器的工作区。右键 LUMI 或托盘图标也可以快速调整。",
    );
    p.line([X, 128., 120., 35.], "角色大小", 15., true, INK);
    for (i, sz) in ["袖珍", "迷你", "标准", "大号"].into_iter().enumerate() {
        p.button(
            [X + 142. + i as f32 * 121., 126., 108., 37.],
            Op::Size(i as u8),
            sz,
            if i == o.size as usize {
                Style::Primary
            } else {
                Style::Plain
            },
        );
    }
    let switches = [
        ("始终置顶", Switch::Top, o.topmost),
        ("全屏时自动隐藏", Switch::Full, o.hide_fullscreen),
        ("停在前台窗沿", Switch::Perch, o.perch),
        ("目光跟随鼠标", Switch::Pointer, o.pointer),
        ("安静陪伴", Switch::Quiet, o.quiet),
        ("减少自主移动", Switch::Reduced, o.reduced),
        ("省电模式", Switch::Economy, o.economy),
        ("鼠标穿透", Switch::Pass, v.ui.pass),
    ];
    for (i, (label, op, on)) in switches.into_iter().enumerate() {
        p.switch(
            X + (i % 2) as f32 * 328.,
            188. + (i / 2) as f32 * 47.,
            288.,
            label,
            op,
            on,
        );
    }
    p.switch(X, 376., 288., "偶尔主动说话", Switch::Chatter, o.chatter);
    p.line(
        [X + 328., 376., 292., 34.],
        "可在托盘右键菜单关闭穿透。",
        13.,
        false,
        MUTED,
    );
    p.divider(418.);
    p.line([X, 431., W, 27.], "本机数据", 16., true, INK);
    p.wrap([X,465.,W,55.],"默认离线，不采集屏幕、键盘内容、剪贴板、窗口标题、浏览记录或文件内容。\n清空全部会移除记忆、成长、学习统计、设置和会话，并恢复离线。",13.,false,MUTED);
    p.button(
        [X, 532., 138., 37.],
        Op::Home,
        if v.ui.hidden {
            "显示 LUMI"
        } else {
            "找回 LUMI"
        },
        Style::Plain,
    );
    p.button(
        [X + 152., 532., 104., 37.],
        Op::Hide,
        if v.ui.hidden {
            "恢复显示"
        } else {
            "暂时隐藏"
        },
        Style::Plain,
    );
    p.button(
        [X + 270., 532., 105., 37.],
        Op::Quit,
        "退出程序",
        Style::Plain,
    );
    p.button(
        [END - 151., 532., 151., 37.],
        Op::Reset,
        "清空全部数据",
        Style::Danger,
    );
}
