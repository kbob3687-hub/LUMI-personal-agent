//! The pet's own state, separate from any opt-in observation of its owner.
use crate::motion::Act;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Life {
    pub energy: f32,
    pub joy: f32,
    pub curiosity: f32,
    pub affection: f32,
    pub boldness: f32,
    pub awake_seconds: f64,
    pub light: u32,
    pub meals: u32,
    pub affection_count: u32,
    pub atlas: crate::atlas::Atlas,
    pub pin: crate::letters::Pin,
}
impl Default for Life {
    fn default() -> Self {
        Self {
            energy: 0.81,
            joy: 0.72,
            curiosity: 0.68,
            affection: 0.09,
            boldness: 0.57,
            awake_seconds: 0.,
            light: 0,
            meals: 0,
            affection_count: 0,
            atlas: crate::atlas::Atlas::default(),
            pin: crate::letters::Pin::default(),
        }
    }
}
impl Life {
    pub fn normalize(&mut self) {
        for v in [
            &mut self.energy,
            &mut self.joy,
            &mut self.curiosity,
            &mut self.affection,
            &mut self.boldness,
        ] {
            *v = if v.is_finite() { v.clamp(0., 1.) } else { 0.55 };
        }
        self.awake_seconds = self.awake_seconds.clamp(0., 1e10);
        if !self.pin.valid(self.awake_seconds) {
            self.pin = crate::letters::Pin::default();
        }
    }
    pub fn stage(&self) -> u8 {
        [5, 23, 75, 200, 520]
            .into_iter()
            .filter(|&k| self.light >= k)
            .count() as u8
    }
    pub fn stage_name(&self) -> &'static str {
        ["初遇", "微光", "弦月", "晨星", "星河", "长明"][self.stage() as usize]
    }
    pub fn nature(&self) -> &'static str {
        if self.affection > 0.72 && self.boldness < 0.54 {
            "黏人的小瞌睡虫"
        } else if self.boldness > 0.71 {
            "爱探险的追光者"
        } else if self.boldness < 0.41 {
            "喜欢安静的守夜狐"
        } else if self.affection > 0.6 {
            "亲近你的星图师"
        } else {
            "慢热又好奇"
        }
    }
    pub fn mood(&self, a: Act) -> &'static str {
        use Act::*;
        match a {
            Sleep => "睡得正香",
            Wave | Pet => "心里暖乎乎",
            Snack => "很满足",
            Study => "入迷了",
            Hunt => "兴致勃勃",
            Held => "有点意外",
            Yawn => "困意来啦",
            _ if self.energy < 0.23 => "想歇一会儿",
            _ if self.joy > 0.87 => "很开心",
            _ if self.curiosity > 0.70 => "有点好奇",
            _ => "很自在",
        }
    }
    pub fn advance(&mut self, a: Act, dt: f32, night: bool) {
        use Act::*;
        // Quiet time counts too. Accrue only when the running simulation
        // crosses a boundary, never for wall time spent away from the app.
        let before = (self.awake_seconds / 1800.).floor();
        self.awake_seconds += f64::from(dt);
        if (self.awake_seconds / 1800.).floor() > before {
            self.glow();
        }
        let expenditure = match a {
            Sleep => -0.0026,
            Lounge => -0.00051,
            Walk | Follow => 0.00084,
            Hunt | Air => 0.0015,
            _ => {
                if night {
                    0.00065
                } else {
                    0.00037
                }
            }
        };
        self.energy -= dt * expenditure;
        self.curiosity += dt
            * match a {
                Study | Hunt => -0.039,
                Walk | Follow => -0.009,
                Sleep => 0.00065,
                _ => 0.0018,
            };
        self.joy += (0.66 + 0.09 * self.affection - self.joy) * (1. - (-dt / 380.).exp());
        if matches!(a, Hunt | Study | Stretch) {
            self.joy += dt * 0.0042;
        }
        self.normalize();
    }
    pub(crate) fn glow(&mut self) {
        self.light = self.light.saturating_add(1);
        self.atlas.lit(self.light);
    }
    pub fn interact(&mut self, action: Act, reward: bool) {
        use Act::*;
        self.joy = (self.joy + 0.055).min(1.);
        if reward {
            self.glow();
            self.affection += (1. - self.affection) * 0.016;
            match action {
                Pet => {
                    self.affection_count = self.affection_count.saturating_add(1);
                    self.boldness *= 0.991;
                }
                Snack => {
                    self.meals = self.meals.saturating_add(1);
                    self.energy += 0.085;
                }
                Hunt | Crouch | Follow => {
                    self.boldness += (1. - self.boldness) * 0.033;
                    self.curiosity += 0.11;
                }
                Sleep | Study | Lounge => self.boldness *= 0.978,
                _ => (),
            }
        }
        self.normalize();
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Decision {
    pub act: Act,
    pub reason: &'static str,
    pub duration: f32,
}
impl Decision {
    pub const fn new(act: Act, duration: f32, reason: &'static str) -> Self {
        Self {
            act,
            reason,
            duration,
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Context {
    pub night: bool,
    pub quiet: bool,
    pub reduced: bool,
    pub near: bool,
    pub perch: bool,
    pub can_jump: bool,
    pub welcome: f32,
    pub settled: bool,
}
pub struct Mind {
    seed: u32,
    recent: VecDeque<Act>,
    last_greeting: f64,
    last_jump: f64,
    last_perch: f64,
    plan: VecDeque<Decision>,
    plan_after: f64,
    previous_routine: u8,
    pub log: VecDeque<Decision>,
}
impl Mind {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            recent: VecDeque::with_capacity(6),
            last_greeting: -8.,
            last_jump: -32.,
            last_perch: -15.,
            plan: VecDeque::with_capacity(3),
            plan_after: 28. + (seed % 49) as f64,
            previous_routine: u8::MAX,
            log: VecDeque::with_capacity(10),
        }
    }
    fn unit(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }
    pub fn record(&mut self, decision: Decision) {
        if self.log.len() >= 9 {
            self.log.pop_back();
        }
        self.log.push_front(decision);
        if self.recent.len() >= 5 {
            self.recent.pop_back();
        }
        self.recent.push_front(decision.act);
    }
    pub fn planned(&self) -> Option<&Decision> {
        self.plan.front()
    }
    pub fn interrupt(&mut self, now: f64) {
        self.plan.clear();
        self.plan_after = self.plan_after.max(now + 22.);
    }
    /// Short, interruptible routines give otherwise isolated actions a purpose.
    /// They are reevaluated between beats, never persisted as a queue of duties.
    fn routine(&mut self, life: &Life, ctx: Context, now: f64) -> Option<Decision> {
        use Act::*;
        if let Some(next) = self.plan.pop_front() {
            return Some(next);
        }
        if now < self.plan_after {
            return None;
        }
        let d = Decision::new;
        let roll = self.unit();
        let mut scene = if life.energy < 0.42 || (ctx.night && roll < 0.25) {
            0
        } else if ctx.perch || roll < 0.42 {
            1
        } else if life.curiosity > 0.5 || roll < 0.76 {
            2
        } else {
            3
        };
        if scene == self.previous_routine {
            scene = (scene + 1) % 4;
        }
        if (ctx.reduced || life.energy < 0.32) && scene >= 2 {
            scene = 1;
        }
        self.previous_routine = scene;
        self.plan_after = now + f64::from(self.between(95., 205.));
        self.plan.extend(match scene {
            0 => [
                d(Wash, 3.5, "睡前先洗干净脸，免得弄脏尾巴。"),
                d(Yawn, 2.6, "脸洗好了，爪子也开始犯困。"),
                d(Sleep, 88., "把鼻尖藏进尾巴里，做一个梦。"),
            ],
            1 => [
                d(Study, 10., "想在星图上找一颗离家最近的星。"),
                d(Listen, 3.6, "书页中间好像传来很轻的响声。"),
                d(Lounge, 21., "原来是风。趴下来等它翻下一页。"),
            ],
            2 => [
                d(Listen, 3.4, "尾巴里有颗星星正在往外挤。"),
                d(
                    Hunt,
                    crate::ritual::DURATION,
                    "它跑出来了，得把这点光接住。",
                ),
                d(Study, 10., "给刚才那点光在图上找个位置。"),
            ],
            _ => [
                d(Stretch, 2.3, "想出去走走，先活动一下爪子。"),
                d(Walk, 4.7, "沿着边缘走一段，数自己的脚印。"),
                d(Wash, 3.4, "散步回来，擦一擦鼻尖的灰。"),
            ],
        });
        self.plan.pop_front()
    }
    pub fn choose(&mut self, life: &Life, ctx: Context, now: f64) -> Decision {
        use Act::*;
        let roll = self.unit();
        let d = Decision::new;
        let last = self.recent.front().copied().unwrap_or(Sit);
        let calm = ctx.quiet || ctx.welcome < 0.30 || (ctx.settled && ctx.welcome < 0.57);
        if calm
            || life.energy < 0.16
            || (ctx.reduced && self.plan.iter().any(|d| matches!(d.act, Walk | Hunt)))
        {
            self.interrupt(now);
        }
        if !self.plan.is_empty()
            && let Some(beat) = self.routine(life, ctx, now)
        {
            return beat;
        }
        if last == Yawn && (life.energy < 0.73 || ctx.quiet) {
            return d(
                Sleep,
                self.between(64., 163.),
                "哈欠打完了，把灯光调暗一点。",
            );
        }
        if last == Sleep && life.energy > 0.31 {
            return d(Stretch, 2.8, "刚睡醒，先把四只爪子伸开。");
        }
        if life.energy < 0.16 {
            return if last == Sleep {
                d(Sleep, 96., "还没睡够，尾巴再盖一会儿。")
            } else {
                d(Yawn, 2.6, "精力快用完了，准备小睡。")
            };
        }
        if calm {
            return if ctx.night || life.energy < 0.56 {
                d(
                    Sleep,
                    self.between(80., 190.),
                    "现在适合安静陪伴，收起小灯。",
                )
            } else if ctx.quiet
                && !ctx.reduced
                && !ctx.settled
                && ctx.welcome >= 0.30
                && last == Lounge
                && roll < 0.19
            {
                // A small stationary gesture after a long rest. Learned
                // focus and reduced motion still take precedence.
                if roll < 0.045 {
                    d(Yawn, 2.6, "尾巴软乎乎的，借它当会儿枕头。")
                } else if roll < 0.11 {
                    d(Wash, 3.4, "悄悄把胡须理顺，不惊动你。")
                } else {
                    d(Listen, 4.2, "竖起耳朵，听纸页轻轻翻过。")
                }
            } else if roll < 0.36 && last != Study {
                d(Study, 16., "安静翻一页星图，陪你忙。")
            } else {
                let why = if ctx.quiet {
                    "把爪子收好，给你留出桌面。"
                } else if ctx.settled {
                    "你在专心做事，我安静趴一会儿。"
                } else {
                    "你说过这时想安静些，我记得。"
                };
                d(Lounge, self.between(27., 61.), why)
            };
        }
        if let Some(first) = self.routine(life, ctx, now) {
            return first;
        }
        let energy = life.energy;
        let curiosity = life.curiosity;
        let activity = (life.boldness * 0.7 + 0.52) * energy;
        let mobile = !ctx.reduced;
        let day = if ctx.night { 0.46 } else { 1. };
        let mut options = Vec::with_capacity(12);
        let mut add = |act, weight: f32, low, high, reason| {
            let penalty = if act == last {
                0.06
            } else if self.recent.iter().take(3).any(|&a| a == act) {
                0.46
            } else {
                1.
            };
            if weight > 0. {
                options.push((act, weight * penalty, low, high, reason));
            }
        };
        add(Sit, 0.87, 5., 12., "尾尖的星星还亮着，坐一会儿。");
        add(
            Listen,
            if ctx.near { 2.7 } else { 0.43 },
            2.3,
            5.8,
            if ctx.near {
                "光标靠近了，耳朵先转了过去。"
            } else {
                "好像有一点动静，竖起耳朵。"
            },
        );
        add(Wash, 0.58, 2.6, 4.6, "刚才把脸颊的毛蹭乱了。");
        add(
            Study,
            0.28 + curiosity * 0.9,
            6.,
            14.,
            "好奇心冒出来了，查查自己的星图。",
        );
        add(
            Lounge,
            0.65 + (1. - energy) * 0.7,
            12.,
            29.,
            if ctx.perch {
                "这里的窗沿刚好托住下巴。"
            } else {
                "任务栏边有个舒服的位置。"
            },
        );
        add(
            Yawn,
            if ctx.night { 0.45 } else { 0.08 } + (1. - energy).powi(3),
            2.6,
            2.6,
            "眼皮有点沉，想打个哈欠。",
        );
        if energy < 0.72 || ctx.night {
            add(
                Sleep,
                (1. - energy) * 0.82 + if ctx.night { 0.40 } else { 0.03 },
                45.,
                126.,
                "把暖和的尾巴卷起来，补一觉。",
            );
        }
        if now - self.last_greeting > 85. && ctx.welcome >= 0.4 {
            add(
                Wave,
                (0.4 + life.affection) * ctx.welcome * 1.25,
                2.4,
                3.2,
                "想跟你打个招呼，不用特意回应。",
            );
        }
        if mobile {
            add(
                Walk,
                activity * day * 2.1,
                2.2,
                5.3,
                "精力还好，去另一边看看。",
            );
            add(
                Hunt,
                activity * day * curiosity * 1.92,
                crate::ritual::DURATION,
                crate::ritual::DURATION,
                "尾巴里跑出了一点光，快抓住它。",
            );
            if ctx.can_jump
                && now - self.last_jump > 32.
                && !(ctx.perch && now - self.last_perch < 40.)
            {
                add(
                    Crouch,
                    activity * day * (0.48 + curiosity),
                    0.22,
                    0.22,
                    "试试能不能跳到另一个落脚点。",
                );
            }
        }
        let mut r = roll * options.iter().map(|v| v.1).sum::<f32>();
        for (act, score, low, high, reason) in options {
            r -= score;
            if r <= 0. {
                if act == Wave {
                    self.last_greeting = now;
                }
                if act == Crouch {
                    self.last_jump = now;
                    if !ctx.perch {
                        self.last_perch = now;
                    }
                }
                return d(act, self.between(low, high), reason);
            }
        }
        d(Sit, 7., "等一颗星星从尾巴里冒出来。")
    }
}
