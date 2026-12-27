//! Kinematics in physical desktop pixels. All decisions and timings use
//! elapsed seconds. The OS adapter only supplies rectangles and a pointer.
use crate::{
    journal::Dock,
    life::{Context, Decision, Life, Mind},
    motion::{Act, Signal},
};
use Act::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}
impl Area {
    pub fn width(self) -> f32 {
        self.right - self.left
    }
    pub fn height(self) -> f32 {
        self.bottom - self.top
    }
    pub fn centered(self) -> f32 {
        (self.left + self.right) * 0.5
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ledge {
    pub id: usize,
    pub left: f32,
    pub right: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Environment {
    pub area: Area,
    pub edge: Option<Ledge>,
    pub scale: f32,
    pub pointer: Option<[f32; 2]>,
    pub night: bool,
    pub quiet: bool,
    pub reduced: bool,
    pub welcome: f32,
    pub settled: bool,
}
impl Default for Environment {
    fn default() -> Self {
        Self {
            area: Area {
                left: 0.,
                top: 0.,
                right: 1920.,
                bottom: 1032.,
            },
            edge: None,
            pointer: None,
            scale: 0.56,
            night: false,
            quiet: false,
            reduced: false,
            welcome: 0.5,
            settled: false,
        }
    }
}
impl Environment {
    pub fn bounds(self) -> (f32, f32) {
        let margin = (self.scale * 182.).min(self.area.width() * 0.47);
        (self.area.left + margin, self.area.right - margin)
    }
    pub fn ceiling(self) -> f32 {
        (self.area.top + self.scale * 309.).min(self.area.bottom)
    }
    pub fn platform(self) -> Option<Ledge> {
        let (left, right) = self.bounds();
        self.edge.filter(|w| {
            w.y >= self.ceiling()
                && w.y <= self.area.bottom - self.scale * 22.
                && (w.right - 34. * self.scale).min(right) > (w.left + 34. * self.scale).max(left)
        })
    }
}
pub struct World {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub face: f32,
    pub mind: Mind,
    pub action: Decision,
    pub perch: Option<Ledge>,
    // User placement only. A side and a relative height, never a window
    // handle. These anchors follow the work area as DPI and displays change.
    seat: Option<(f32, f32)>,
    pub typing: bool,
    pub time: f64,
    pub age: f32,
    skip_edge: Option<usize>,
    last_touch: f64,
    earned: bool,
    until_wake: bool,
    after_landing: Option<Decision>,
    greeting_in: f64,
    pub look: [f32; 2],
    pub focus: f32,
    near: bool,
    was_near: bool,
    was_quiet: bool,
    stroke: f32,
    stroke_ready: f64,
    follow_target: f32,
}
impl World {
    pub fn new(env: Environment, seed: u32) -> Self {
        let (l, r) = env.bounds();
        let mut mind = Mind::new(seed);
        let hello = Decision::new(Wave, 2.6, "新的一天，从招招爪开始。");
        mind.record(hello);
        Self {
            x: r - (r - l) * 0.12,
            y: env.area.bottom,
            vx: 0.,
            vy: 0.,
            face: -1.,
            mind,
            action: hello,
            perch: None,
            seat: None,
            typing: false,
            time: 0.,
            age: 0.,
            skip_edge: None,
            last_touch: -10.,
            earned: false,
            until_wake: false,
            after_landing: None,
            greeting_in: 0.,
            look: [0., 0.],
            focus: 0.,
            near: false,
            was_near: false,
            was_quiet: false,
            stroke: 0.,
            stroke_ready: 0.,
            follow_target: r,
        }
    }
    pub fn act(&self) -> Act {
        self.action.act
    }
    pub fn pinned_sleep(&self) -> bool {
        self.until_wake
    }
    pub fn side(&self) -> f32 {
        self.seat.map_or(0., |a| a.0)
    }
    pub fn dock(&self) -> Option<Dock> {
        self.seat.map(|(dir, fraction)| {
            let percent = (fraction.clamp(0., 1.) * 100.).round() as u8;
            if dir < 0. {
                Dock::Left(percent)
            } else {
                Dock::Right(percent)
            }
        })
    }
    pub fn restore_dock(&mut self, env: Environment, dock: Dock) {
        let (dir, percent) = match dock {
            Dock::Left(h) => (-1., h),
            Dock::Right(h) => (1., h),
        };
        self.attach(env, dir, percent.min(100) as f32 * 0.01);
    }
    pub fn sit_at_side(&mut self, env: Environment) {
        let d = if self.x < env.area.centered() {
            -1.
        } else {
            1.
        };
        let height = (env.area.bottom - env.ceiling()).max(1.);
        let fraction = if self.y > env.area.bottom - 60. * env.scale {
            0.58
        } else {
            ((self.y - env.ceiling()) / height).clamp(0., 1.)
        };
        self.attach(env, d, fraction);
    }
    fn attach(&mut self, env: Environment, d: f32, fraction: f32) {
        self.perch = None;
        self.skip_edge = None;
        self.seat = Some((d, fraction));
        self.face = -d;
        self.mind.interrupt(self.time);
        self.set(Decision::new(Land, 0.43, "在屏幕边上找到一截小树枝。"));
        self.support(env);
    }
    fn set(&mut self, d: Decision) {
        if !matches!(d.act, Crouch | Air | Land) {
            self.after_landing = None;
        }
        self.action = d;
        self.age = 0.;
        self.earned = false;
        if d.act != Sleep {
            self.until_wake = false;
        }
        if !d.act.moving() && !matches!(d.act, Air | Held) {
            self.vx = 0.;
        }
        if !matches!(d.act, Air | Held) {
            self.vy = 0.;
        }
        self.mind.record(d);
    }
    pub fn home(&mut self, env: Environment) {
        self.seat = None;
        self.mind.interrupt(self.time);
        let (l, r) = env.bounds();
        self.x = r - (r - l) * 0.12;
        self.y = env.area.bottom;
        self.perch = None;
        self.skip_edge = None;
        self.set(Decision::new(Sit, 5., "回到任务栏，找到了熟悉的角落。"));
    }
    pub fn drop_to_floor(&mut self, env: Environment) {
        self.seat = None;
        self.skip_edge = self.perch.map(|p| p.id);
        self.perch = None;
        if self.y < env.area.bottom - 1. {
            self.vx = 0.;
            self.vy = 0.;
            self.set(Decision::new(Air, 4., "从窗沿跳回任务栏。"));
        } else {
            self.y = env.area.bottom;
            self.set(Decision::new(Sit, 4., "已经在任务栏边啦。"));
        }
    }
    pub fn interact(&mut self, life: &mut Life, act: Act) {
        if self.act() == Held || self.act() == Air {
            return;
        }
        self.mind.interrupt(self.time);
        self.after_landing = None;
        let prompt = match act {
            Walk => Decision::new(Walk, 4.8, "一起沿着桌面看看风景。"),
            Pet => Decision::new(Pet, 2.25, "感受到你的手，忍不住蹭一蹭。"),
            Snack => Decision::new(Snack, 3.2, "你给的星星饼干，慢慢吃。"),
            Follow => Decision::new(Follow, 14., "追着光标玩一会儿。"),
            Crouch => Decision::new(Crouch, 0.22, "收到你的起跳邀请。"),
            Sleep => Decision::new(Sleep, 3600., "你说可以睡了。轻点我就醒。"),
            Stretch => Decision::new(Stretch, 2.5, "听见你叫我，伸个懒腰。"),
            Hunt => Decision::new(Hunt, crate::ritual::DURATION, "一起把萤火追回来。"),
            Listen => Decision::new(Listen, 3.5, "听见你在叫我。"),
            Study => Decision::new(Study, 11., "和你一起看星图。"),
            Wash => Decision::new(Wash, 3.4, "打理一下胡须。"),
            Lounge => Decision::new(Lounge, 40., "把下巴搁在前爪上。"),
            _ => Decision::new(Wave, 2.6, "听见你了，我在这里。"),
        };
        let reward = self.time - self.last_touch >= 4.;
        if reward {
            self.last_touch = self.time;
        }
        life.interact(prompt.act, reward);
        if self.seat.is_some() && matches!(act, Walk | Follow) {
            self.after_landing = Some(prompt);
            self.set(Decision::new(
                Crouch,
                0.22,
                "从树枝上跳下来，和你一起出发。",
            ));
            return;
        }
        self.set(prompt);
        self.until_wake = act == Sleep;
    }
    pub fn drag(&mut self, env: Environment, pos: [f32; 2], velocity: [f32; 2]) {
        self.seat = None;
        if self.act() != Held {
            self.mind.interrupt(self.time);
            self.set(Decision::new(Held, 3600., "被你轻轻抱了起来。"));
        }
        self.perch = None;
        self.skip_edge = None;
        // Keep the entire body visible while held. The docking position
        // and the last drag frame have the same horizontal support point.
        let (left, right) = env.bounds();
        self.x = pos[0].clamp(left, right);
        self.y = pos[1].clamp(env.ceiling(), env.area.bottom);
        self.vx = velocity[0].clamp(-1400., 1400.);
        self.vy = velocity[1].clamp(-1400., 1400.);
    }
    pub fn release(&mut self, env: Environment) {
        if self.act() != Held {
            return;
        }
        self.vx = self.vx.clamp(-810. * env.scale, 810. * env.scale);
        self.vy = self.vy.clamp(-650. * env.scale, 490. * env.scale);
        let (left, right) = env.bounds();
        if (self.x <= left + 0.5 || self.x >= right - 0.5)
            && self.y < env.area.bottom - 65. * env.scale
            && self.vx.hypot(self.vy) < 235. * env.scale
        {
            self.sit_at_side(env);
            return;
        }
        if let Some(w) = env.platform().filter(|w| {
            self.x > w.left
                && self.x < w.right
                && (w.y - self.y).abs() < 35. * env.scale
                && self.vy.abs() < 200. * env.scale
        }) {
            self.land(w.y, Some(w));
        } else {
            self.set(Decision::new(Air, 4., "张开爪子，找一处落脚点。"));
        }
        self.clamp_x(env);
    }
    fn clamp_x(&mut self, env: Environment) {
        let (l, r) = env.bounds();
        self.x = self.x.clamp(l, r);
    }
    fn land(&mut self, y: f32, perch: Option<Ledge>) {
        self.y = y;
        self.perch = perch;
        self.skip_edge = None;
        self.set(Decision::new(
            Land,
            0.43,
            if perch.is_some() {
                "爪子碰到窗沿了，站稳。"
            } else {
                "屈屈腿，接住落地的力道。"
            },
        ));
    }
    fn launch(&mut self, env: Environment) {
        self.seat = None;
        let (l, r) = env.bounds();
        let s = env.scale;
        let mut rise = self.mind.between(145., 238.) * s;
        let mut goal = (self.x + self.face * self.mind.between(124., 258.) * s).clamp(l, r);
        self.skip_edge = self.perch.take().map(|w| w.id);
        if let Some(w) = env.platform().filter(|w| Some(w.id) != self.skip_edge) {
            let dx = (w.left - self.x).max(self.x - w.right).max(0.);
            let height = self.y - w.y;
            if height > 0. && height < 530. * s && dx < 320. * s {
                rise = height + 70. * s;
                let a = (w.left + 41. * s).max(l);
                let b = (w.right - 41. * s).min(r);
                if a <= b {
                    goal = self.x.clamp(a, b);
                }
            }
        }
        rise = rise.min((self.y - env.ceiling()).max(0.));
        let gravity = 2950. * s;
        self.vy = -(2. * gravity * rise).sqrt();
        let air_time = (2. * self.vy.abs() / gravity).max(0.33);
        self.vx = ((goal - self.x) / air_time).clamp(-760. * s, 760. * s);
        self.set(Decision::new(Air, 3., "借一点弹力，看看上面的风景。"));
    }
    fn fall(&mut self, env: Environment, dt: f32) {
        let old = self.y;
        self.vy += 2950. * env.scale * dt;
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        let (l, r) = env.bounds();
        if self.x < l || self.x > r {
            self.vx *= -0.32;
            self.clamp_x(env);
        }
        if self.y < env.ceiling() {
            self.y = env.ceiling();
            self.vy = self.vy.abs() * 0.14;
        }
        if let Some(w) = env.platform().filter(|w| {
            Some(w.id) != self.skip_edge
                && self.vy >= 0.
                && old <= w.y + 0.5
                && self.y >= w.y
                && self.x > w.left + 13. * env.scale
                && self.x < w.right - 13. * env.scale
        }) {
            self.land(w.y, Some(w));
        } else if self.y >= env.area.bottom && self.vy >= 0. {
            self.land(env.area.bottom, None);
        }
    }
    fn support(&mut self, env: Environment) {
        if let Some((side, height)) = self.seat {
            let (left, right) = env.bounds();
            self.x = if side < 0. { left } else { right };
            self.y = env.ceiling() + (env.area.bottom - env.ceiling()) * height;
            return;
        }
        if let Some(old) = self.perch {
            if let Some(w) = env.platform().filter(|w| w.id == old.id) {
                self.x += w.left - old.left;
                self.clamp_x(env);
                if self.x > w.left && self.x < w.right {
                    self.y = w.y;
                    self.perch = Some(w);
                    return;
                }
            }
            self.perch = None;
            self.set(Decision::new(Air, 4., "窗沿移走了，回到桌面。"));
        } else {
            self.y = env.area.bottom;
        }
        self.clamp_x(env);
    }
    fn walk(&mut self, env: Environment, dt: f32) {
        let s = env.scale;
        let (mut left, mut right) = env.bounds();
        if let Some(w) = self.perch {
            left = left.max(w.left + 23. * s);
            right = right.min(w.right - 23. * s);
            if left >= right {
                self.drop_to_floor(env);
                return;
            }
        }
        let dist = self.follow_target - self.x;
        let following = self.act() == Follow;
        let target = if following {
            if dist.abs() < 48. * s {
                0.
            } else {
                self.face = dist.signum();
                (dist * 2.9).clamp(-263. * s, 263. * s)
            }
        } else {
            let remaining = self.action.duration - self.age;
            self.face * 143. * s * (remaining / 0.28).clamp(0., 1.)
        };
        self.vx += (target - self.vx) * (1. - (-dt * 9.).exp());
        self.x += self.vx * dt;
        if self.x < left || self.x > right {
            self.face = if self.x < left { 1. } else { -1. };
            self.x = self.x.clamp(left, right);
            self.vx = 0.;
            if !following {
                self.set(Decision::new(Listen, 3.3, "到边缘啦，先探探路。"));
            }
        }
    }

    fn decide(&mut self, life: &Life, env: Environment) {
        if self.typing {
            self.set(Decision::new(Listen, 4.8, "你在跟我说话，我停下来听。"));
            return;
        }
        let ctx = Context {
            night: env.night,
            quiet: env.quiet,
            reduced: env.reduced || self.seat.is_some(),
            near: self.near,
            perch: self.perch.is_some() || self.seat.is_some(),
            can_jump: self.seat.is_none() && self.y - env.ceiling() > 46. * env.scale,
            welcome: env.welcome,
            settled: env.settled,
        };
        let choice = self.mind.choose(life, ctx, self.time);
        if self.seat.is_some() && matches!(choice.act, Walk | Follow | Crouch) {
            self.set(Decision::new(Lounge, 14., "把尾巴收好，挂在树枝上歇歇。"));
            return;
        }
        if matches!(choice.act, Walk | Crouch) {
            let (l, r) = env.bounds();
            if self.x - l < 160. * env.scale {
                self.face = 1.;
            } else if r - self.x < 160. * env.scale {
                self.face = -1.;
            } else if self.mind.between(0., 1.) < 0.41 {
                self.face *= -1.;
            }
        }
        self.set(choice);
    }
    /// Tap zones follow the current pose, including the side of the tail.
    /// Distances are in the artist's local space, relative to the feet.
    pub fn tap_action(&self, offset: [f32; 2], pose: crate::motion::Pose) -> Act {
        let [x, y] = offset;
        if self.act() == Sleep {
            Stretch
        } else if x * pose.tail_side > 92. && y > -164. {
            Hunt
        } else if x.abs() < 18. && (y + 68.).abs() < 17. && pose.lie < 0.35 {
            Wave
        } else {
            Pet
        }
    }
    fn notice(&mut self, env: Environment, dt: f32) {
        self.near = false;
        self.focus = 0.;
        self.stroke = (self.stroke - 55. * dt).max(0.);
        if let Some([x, y]) = env.pointer {
            let dx = (x - self.x) / env.scale;
            let dy = (y - self.y) / env.scale + 135.;
            let dist = dx.hypot(dy);
            let previous = self.look[0];
            self.look = [(dx / 125.).clamp(-1., 1.), (dy / 109.).clamp(-1., 1.)];
            self.near = dist < 205.;
            self.focus = if self.act() == Follow {
                1.
            } else {
                ((550. - dist) / 415.).clamp(0., 1.)
            };
            self.follow_target = x;
            // A sustained stroke over the forehead can elicit a nuzzle.
            // Reuse the eye target from the last tick. Neither the path nor
            // this decaying scalar is saved or fed to the app predictor.
            if self.was_near
                && self.time >= self.stroke_ready
                && !env.quiet
                && !env.reduced
                && env.welcome >= 0.33
                && !env.settled
                && matches!(self.act(), Sit | Listen | Study)
                && dx.abs() < 77.
                && (-94. ..=-12.).contains(&dy)
            {
                self.stroke += ((self.look[0] - previous).abs() * 125.).min(dt * 550.);
                if self.stroke > 135. {
                    self.stroke = 0.;
                    self.stroke_ready = self.time + 12.;
                    self.set(Decision::new(Pet, 2.25, "额头被轻轻摸了两下，蹭蹭你的手。"));
                }
            } else {
                self.stroke = 0.;
            }
            if self.near
                && !self.was_near
                && self.time >= self.greeting_in
                && !env.quiet
                && !env.reduced
                && !env.settled
                && env.welcome > 0.32
                && matches!(self.act(), Sit | Lounge)
                && self.age > 2.
            {
                self.set(Decision::new(Listen, 3.9, "发现光标来到身边，悄悄看一眼。"));
                self.greeting_in = self.time + 22.;
            }
        } else {
            self.look = [0., 0.];
            self.stroke = 0.;
            self.follow_target = self.x;
        }
        self.was_near = self.near;
    }
    pub fn tick(&mut self, life: &mut Life, env: Environment, dt: f32) {
        let dt = dt.clamp(0., 0.5);
        self.notice(env, dt);
        if self.act().grounded() {
            self.support(env);
        }
        if env.quiet && !self.was_quiet && self.act().grounded() && !self.until_wake {
            self.mind.interrupt(self.time);
            self.set(Decision::new(Lounge, 25., "进入安静模式，陪你专心做事。"));
        }
        self.was_quiet = env.quiet;
        life.advance(self.act(), dt, env.night);
        let n = (dt * 100.).ceil().max(1.) as usize;
        let h = dt / n as f32;
        for _ in 0..n {
            self.time += f64::from(h);
            self.age += h;
            if !self.earned && life.atlas.milestone(self.act(), self.age) {
                self.earned = true;
                if self.act() == Hunt {
                    life.glow();
                }
            }
            match self.act() {
                Held => {
                    continue;
                }
                Air => {
                    self.fall(env, h);
                    continue;
                }
                Walk | Follow => self.walk(env, h),
                _ => (),
            }
            if self.age >= self.action.duration && !self.until_wake {
                match self.act() {
                    Crouch => self.launch(env),
                    Land => {
                        if let Some(order) = self.after_landing.take().filter(|_| !self.typing) {
                            self.set(order);
                        } else {
                            self.set(Decision::new(
                                if self.perch.is_some() || self.seat.is_some() {
                                    Lounge
                                } else {
                                    Sit
                                },
                                6.,
                                "站稳了，看看四周。",
                            ));
                        }
                    }
                    _ => self.decide(life, env),
                }
            }
        }
    }
    pub fn signal(&self, life: &Life, env: Environment) -> Signal {
        Signal {
            act: self.act(),
            age: self.age,
            time: (self.time % (std::f64::consts::TAU * 100.)) as f32,
            direction: self.face,
            vx: self.vx / env.scale,
            vy: self.vy / env.scale,
            look: self.look,
            focus: self.focus,
            energy: life.energy,
            joy: life.joy,
            stars: life.stage(),
            pin: life.pin.visible(life.awake_seconds),
            side: self.side(),
            reduced: env.reduced,
        }
    }
}
