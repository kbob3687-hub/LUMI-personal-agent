//! Desktop conversation policy. No sockets, OS polling, logs or message history.
//! The only automatic phrases are authored observations about the pet itself.
use crate::{
    habitat::{Area, Environment},
    motion::Act,
};

pub const INPUT_W: f32 = 282.;
pub const INPUT_H: f32 = 46.;

#[derive(Clone, Copy)]
pub struct Anchor {
    pub work: Area,
    pub x: f32,
    pub top: f32,
    pub feet: f32,
    pub scale: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub left: i32,
    pub top: i32,
    pub tip: i32,
    pub above: bool,
}
impl Anchor {
    pub fn scale_for(work: Area, dpi: u32) -> f32 {
        (dpi as f32 / 96.)
            .clamp(0.8, 3.)
            .min(work.width() / (INPUT_W + 9.))
            .min(work.height() / 159.)
            .max(0.1)
    }
    /// Width/height in physical pixels. Keep a speech tail pointing towards
    /// the character even when the body of the balloon slides along an edge.
    pub fn place(self, width: i32, height: i32) -> Placement {
        let (w, h) = (width as f32, height as f32);
        let pad = 4. * self.scale;
        let left = (self.x - w * 0.5).clamp(
            self.work.left + pad,
            (self.work.right - w - pad).max(self.work.left + pad),
        );
        let high = self.top - h;
        let low = self.feet + pad;
        let above = high >= self.work.top + pad || low + h > self.work.bottom - pad;
        let top = if above { high } else { low }.clamp(
            self.work.top + pad,
            (self.work.bottom - h - pad).max(self.work.top + pad),
        );
        let inset = (21. * self.scale).min(w * 0.45);
        Placement {
            left: left.round() as i32,
            top: top.round() as i32,
            tip: (self.x - left).clamp(inset, w - inset).round() as i32,
            above,
        }
    }
}

/// Restrict ambient speech to small, legible pieces. The full explicit
/// conversation stays in the notebook for the current session.
pub fn excerpt(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut used = 0;
    for c in text.chars().filter(|c| !c.is_control() || *c == '\n') {
        let cells = if c.is_ascii() { 1 } else { 2 };
        if c == '\n' || used + cells > 32 {
            if !line.trim().is_empty() {
                lines.push(line.trim().to_owned());
            }
            if lines.len() == 3 {
                let last = &mut lines[2];
                last.truncate(last.char_indices().nth_back(1).map_or(0, |p| p.0));
                last.push('…');
                return lines;
            }
            line.clear();
            used = 0;
            if c == '\n' {
                continue;
            }
        }
        if used > 0 || !c.is_whitespace() {
            line.push(c);
            used += cells;
        }
    }
    if !line.trim().is_empty() {
        lines.push(line.trim().to_owned());
    }
    if lines.is_empty() {
        lines.push("我在听。".into());
    }
    lines
}

pub fn duration(text: &str) -> f64 {
    (3.4 + text.chars().count().min(60) as f64 * 0.165).clamp(4.2, 12.)
}

/// Passive speech is sparse and never contains a journal entry, prediction,
/// app name, model output or an inference about what the person is doing.
pub struct Voice {
    next: f64,
    greeted: bool,
    cycle: u32,
    previous: Act,
}
impl Default for Voice {
    fn default() -> Self {
        Self {
            next: 1.25,
            greeted: false,
            cycle: 0,
            previous: Act::Sit,
        }
    }
}
impl Voice {
    pub fn later(&mut self, now: f64) {
        self.greeted = true;
        self.next = self.next.max(now + 270.);
    }
    pub fn consider(
        &mut self,
        now: f64,
        act: Act,
        env: Environment,
        allowed: bool,
        letter: bool,
    ) -> Option<&'static str> {
        let changed = act != self.previous;
        self.previous = act;
        let quiet = !allowed || env.quiet || env.settled || env.welcome < 0.40;
        if quiet {
            self.later(now);
            return None;
        }
        if letter {
            self.later(now);
            return Some("有一封给你的信，放在星图里了。");
        }
        if now < self.next {
            return None;
        }
        if !self.greeted {
            self.greeted = true;
            self.next = now + 490.;
            return Some("点我说句话，拖我去散步。");
        }
        if !changed || env.night {
            return None;
        }
        let second = self.cycle % 2 == 1;
        let message = match act {
            Act::Study if second => "这页我记得，有颗星星会眨眼。",
            Act::Study => "我翻一会儿书，就坐这儿。",
            Act::Wash if second => "胡须上沾了一粒星星。",
            Act::Wash => "等一下，我把脸洗好。",
            Act::Stretch => "好长好长的一个懒腰。",
            Act::Hunt if second => "嘘，光点要飞出来了。",
            Act::Hunt => "尾巴里的小灯又跑了！",
            Act::Wave => "路过，跟你打个招呼。",
            Act::Lounge if env.welcome >= 0.55 => "你忙你的，我趴一小会儿。",
            Act::Yawn => "我先眯一会儿，轻点我就醒。",
            _ => return None,
        };
        self.cycle = self.cycle.wrapping_add(1);
        // Neutral feedback allows a phrase about every 14–19 minutes.
        self.next = now
            + ((810. + ((self.cycle.wrapping_mul(197)) % 289) as f64)
                * (1.6 - 1.2 * f64::from(env.welcome.clamp(0., 1.))))
            .max(360.);
        Some(message)
    }
}

pub fn tap_line(act: Act) -> &'static str {
    match act {
        Act::Stretch => "唔，醒啦。",
        Act::Wave => "叮，听见啦。",
        Act::Hunt => "看，尾巴里有光！",
        _ => "嗯？我在听。",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anchors_clamp_to_each_monitor_and_flip_by_the_ears() {
        for origin in [-1760., 0., 1920.] {
            for dpi in [96, 120, 144, 192, 288] {
                for (width, height) in [(820., 540.), (1280., 720.), (1920., 1032.)] {
                    let area = Area {
                        left: origin,
                        top: -288.,
                        right: origin + width,
                        bottom: -288. + height,
                    };
                    let scale = Anchor::scale_for(area, dpi);
                    for x in [origin + 35., area.centered(), area.right - 35.] {
                        let a = Anchor {
                            work: area,
                            x,
                            top: area.bottom - 137.,
                            feet: area.bottom,
                            scale,
                        };
                        let (w, h) = (
                            (INPUT_W * scale).round() as i32,
                            (INPUT_H * scale).round() as i32,
                        );
                        let p = a.place(w, h);
                        assert!(
                            p.above && p.left as f32 >= origin && (p.left + w) as f32 <= area.right
                        );
                        assert!(p.tip > 0 && p.tip < w && p.top as f32 >= area.top);
                        let low = Anchor {
                            top: area.top + 12.,
                            feet: area.top + 145.,
                            ..a
                        }
                        .place(w, h);
                        assert!(!low.above && (low.top + h) as f32 <= area.bottom);
                    }
                }
            }
        }
    }
    #[test]
    fn quiet_and_feedback_suppress_greetings_and_unprompted_speech() {
        let env = Environment::default();
        let mut voice = Voice::default();
        assert_eq!(voice.consider(1., Act::Wave, env, true, false), None);
        assert!(voice.consider(2., Act::Wave, env, true, false).is_some());
        assert_eq!(voice.consider(78., Act::Hunt, env, true, false), None);
        for alternate in [
            Environment { quiet: true, ..env },
            Environment {
                welcome: 0.18,
                ..env
            },
            Environment {
                settled: true,
                ..env
            },
        ] {
            assert_eq!(voice.consider(555., Act::Wave, alternate, true, true), None);
        }
        assert_eq!(voice.consider(969., Act::Study, env, false, false), None);
        assert!(voice.consider(1288., Act::Wash, env, true, false).is_some());
        assert_eq!(voice.consider(1291., Act::Hunt, env, true, false), None);
        assert!(voice.consider(1360., Act::Study, env, true, true).is_some());
    }
    #[test]
    fn speech_never_breaks_unicode_or_sprawls_across_the_screen() {
        for s in [
            "这是一段很长的聊天消息。".repeat(10),
            "A".repeat(200),
            "繁體\n\n第二行\n第三行\n第四行".into(),
        ] {
            let lines = excerpt(&s);
            assert_eq!(lines.len(), 3);
            assert!(lines[2].ends_with('…'));
            assert!(lines.iter().all(|l| l.chars().count() <= 32));
        }
        assert_eq!(excerpt("我在。"), vec!["我在。"]);
    }
}
