//! The simulation gives the animator intentions. The rig preserves momentum
//! across changes of intention and owns neither the desktop nor any data.
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Act {
    #[default]
    Sit,
    Listen,
    Walk,
    Crouch,
    Air,
    Land,
    Held,
    Lounge,
    Sleep,
    Stretch,
    Wash,
    Wave,
    Pet,
    Snack,
    Hunt,
    Study,
    Yawn,
    Follow,
}

impl Act {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sit => "坐着发呆",
            Self::Listen => "侧耳听",
            Self::Walk => "沿边散步",
            Self::Crouch => "准备起跳",
            Self::Air => "在空中",
            Self::Land => "轻轻落地",
            Self::Held => "被抱起来",
            Self::Lounge => "趴着歇脚",
            Self::Sleep => "团成一团睡觉",
            Self::Stretch => "伸个懒腰",
            Self::Wash => "洗洗脸",
            Self::Wave => "招招爪",
            Self::Pet => "蹭蹭手心",
            Self::Snack => "吃星星饼干",
            Self::Hunt => "扑萤火",
            Self::Study => "翻星图",
            Self::Yawn => "打哈欠",
            Self::Follow => "跟着光标走",
        }
    }
    pub fn moving(self) -> bool {
        matches!(self, Self::Walk | Self::Follow)
    }
    pub fn grounded(self) -> bool {
        !matches!(self, Self::Held | Self::Air)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Signal {
    pub act: Act,
    pub age: f32,
    pub time: f32,
    pub direction: f32,
    /// Horizontal motion and vertical motion in logical pet units per second.
    pub vx: f32,
    pub vy: f32,
    pub look: [f32; 2],
    pub focus: f32,
    pub energy: f32,
    pub joy: f32,
    pub stars: u8,
    pub pin: Option<u8>,
    pub side: f32,
    pub reduced: bool,
}
impl Default for Signal {
    fn default() -> Self {
        Self {
            act: Act::Sit,
            age: 0.,
            time: 0.,
            direction: -1.,
            vx: 0.,
            vy: 0.,
            look: [0., 0.],
            focus: 0.,
            energy: 0.85,
            joy: 0.7,
            stars: 0,
            pin: None,
            side: 0.,
            reduced: false,
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub t: f32,
    pub chase_age: f32,
    pub snack_age: f32,
    pub book_age: f32,
    pub breath: f32,
    pub gaze: [f32; 2],
    pub eyelid: f32,
    pub head_roll: f32,
    pub pitch: f32,
    pub turn: f32,
    pub ears: [f32; 2],
    pub walk: f32,
    pub stride: f32,
    pub compression: f32,
    pub air: f32,
    pub hang: f32,
    pub velocity: f32,
    pub wind: f32,
    pub lie: f32,
    pub sleep: f32,
    pub stretch: f32,
    pub wash: f32,
    pub wave: f32,
    pub happy: f32,
    pub eat: f32,
    pub hunt: f32,
    pub read: f32,
    pub yawn: f32,
    pub surprise: f32,
    pub pet: f32,
    pub lantern: f32,
    pub wag: f32,
    pub tail_side: f32,
    pub energy: f32,
    pub stars: u8,
    pub pin: Option<u8>,
    pub side: f32,
}
#[derive(Default)]
struct Spring {
    pub value: f32,
    pub speed: f32,
}
impl Spring {
    fn advance(&mut self, target: f32, hz: f32, damping: f32, dt: f32) -> f32 {
        // Integrate in short substeps so idle throttling and a slow monitor
        // never launch an ear or the lantern into an unstable oscillation.
        let w = hz * TAU;
        let n = (dt * 120.).ceil().max(1.) as usize;
        let h = dt / n as f32;
        for _ in 0..n {
            self.speed += ((target - self.value) * w * w - 2. * damping * w * self.speed) * h;
            self.value += self.speed * h;
        }
        self.value
    }
}
#[derive(Default)]
pub struct Animator {
    pose: Pose,
    roll: Spring,
    ears: [Spring; 2],
    light: Spring,
    tail: Spring,
    old_roll: f32,
    last_vx: f32,
    last_vy: f32,
    blink: f32,
    blink_at: f32,
    seed: u32,
    glance: [f32; 2],
    glance_at: f32,
    flick: f32,
    flick_at: f32,
    flick_side: usize,
    elapsed: f32,
}
pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn approach(old: f32, to: f32, rate: f32, dt: f32) -> f32 {
    to + (old - to) * (-rate * dt).exp()
}
fn noise(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / 16777216.
}
pub fn pulse(t: f32, at: f32, width: f32) -> f32 {
    let k = ((t - at) / width).abs().min(1.);
    1. - smooth(k)
}
impl Animator {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            blink_at: 2.1,
            blink: 1.,
            glance_at: 1.5,
            flick_at: 1.15,
            flick: 1.,
            pose: Pose {
                tail_side: 1.,
                energy: 0.85,
                ..Pose::default()
            },
            ..Self::default()
        }
    }
    pub fn frame(&mut self, s: Signal, dt: f32) -> Pose {
        use Act::*;
        let dt = dt.clamp(0., 0.35);
        let act = s.act;
        let t = s.time;
        let a = s.age;
        self.elapsed += dt;
        if self.elapsed > 1200. {
            self.elapsed -= 1200.;
            self.blink_at -= 1200.;
            self.glance_at -= 1200.;
            self.flick_at -= 1200.;
        }
        let p = &mut self.pose;
        p.t = t;
        p.energy = s.energy;
        p.stars = s.stars;
        p.pin = s.pin;
        p.side = s.side;
        if act == Hunt {
            p.chase_age = a;
        }
        if act == Snack {
            p.snack_age = a;
        }
        if act == Study {
            p.book_age = a;
        }
        let amp = if s.reduced { 0.24 } else { 1. };
        let switch =
            |was: f32, is: bool, speed: f32| approach(was, if is { 1. } else { 0. }, speed, dt);
        p.sleep = switch(p.sleep, act == Sleep, 4.8);
        p.lie = switch(
            p.lie,
            matches!(act, Lounge | Sleep | Stretch),
            if act == Stretch { 7. } else { 5.4 },
        );
        p.walk = switch(p.walk, act.moving() && s.vx.abs() > 4., 12.);
        p.hang = switch(p.hang, act == Held, 13.);
        p.air = switch(p.air, act == Air, 19.);
        p.stretch = switch(p.stretch, act == Stretch, 6.);
        p.wash = switch(p.wash, act == Wash, 8.);
        p.wave = switch(p.wave, act == Wave, 9.);
        p.pet = switch(p.pet, act == Pet, 8.);
        p.eat = switch(p.eat, act == Snack && a < 2.79, 8.);
        p.hunt = switch(p.hunt, act == Hunt, 9.);
        p.read = switch(p.read, act == Study, 5.);
        p.yawn = approach(
            p.yawn,
            if act == Yawn {
                smooth(a / 0.42) * smooth((2.45 - a) / 0.75)
            } else {
                0.
            },
            9.,
            dt,
        );
        p.happy = approach(
            p.happy,
            match act {
                Pet | Stretch => 1.,
                Wave => 0.93,
                Snack => pulse(a, 0.83, 0.38)
                    .max(pulse(a, 1.72, 0.38))
                    .max(pulse(a, 2.69, 0.53)),
                Hunt => crate::ritual::caught(a),
                Wash => 0.98,
                _ => 0.,
            },
            11.,
            dt,
        );
        p.surprise = switch(p.surprise, matches!(act, Air | Held | Listen | Hunt), 7.);
        let target = match act {
            Crouch => smooth(a / 0.20),
            Land => pulse(a, 0.065, 0.175) - 0.26 * pulse(a, 0.26, 0.11),
            Hunt => 0.28 * pulse(a, 1.71, 0.27) + 0.48 * pulse(a, 2.66, 0.29),
            _ => 0.,
        };
        p.compression = approach(p.compression, target, 28., dt);
        p.stride = (p.stride + dt * s.vx.abs() / 124. * TAU) % TAU;
        p.turn = approach(
            p.turn,
            if act.moving() && s.vx.abs() > 4. {
                s.direction * 0.90
            } else if act == Air {
                s.direction * 0.46
            } else {
                0.
            },
            9.,
            dt,
        );
        if act.moving() || act == Crouch || act == Air {
            p.tail_side = approach(p.tail_side, -s.direction, 6.5, dt);
        } else {
            p.tail_side = approach(p.tail_side, p.tail_side.signum(), 7., dt);
        }
        p.velocity = approach(p.velocity, (s.vy / 700.).clamp(-1., 1.), 13., dt);
        p.wind = approach(p.wind, (s.vx / 380.).clamp(-1., 1.), 8., dt);
        if self.elapsed >= self.glance_at {
            self.glance = [
                (noise(&mut self.seed) - 0.5) * 1.36,
                (noise(&mut self.seed) - 0.55) * 0.9,
            ];
            self.glance_at = self.elapsed + 0.6 + noise(&mut self.seed) * 3.4;
        }
        let mut look = [
            self.glance[0] * (1. - s.focus) + s.look[0] * s.focus,
            self.glance[1] * (1. - s.focus) + s.look[1] * s.focus,
        ];
        if act == Study {
            look = [0.67 * (a * 3.2).sin(), 0.95];
        }
        if act == Hunt {
            let [x, y] = crate::ritual::light(a, p.tail_side.signum());
            look = [x / 104., (y + 142.) / 79.];
        }
        if act == Snack {
            look = [0., 0.86];
        }
        if act == Held {
            look = [0., -0.85];
        }
        for (eye, target) in p.gaze.iter_mut().zip(look) {
            *eye = approach(
                *eye,
                target.clamp(-1., 1.),
                if s.reduced { 7. } else { 23. },
                dt,
            );
        }
        self.blink += dt;
        if self.elapsed >= self.blink_at {
            self.blink = 0.;
            self.blink_at = self.elapsed
                + if noise(&mut self.seed) < 0.105 {
                    0.36
                } else {
                    2.4 + noise(&mut self.seed) * 4.1
                };
        }
        let blink = smooth(self.blink / 0.068) * smooth((0.205 - self.blink) / 0.108);
        p.eyelid = blink
            .max(p.sleep)
            .max(p.happy)
            .max(p.yawn)
            .max((0.4 - s.energy).max(0.) * 0.56)
            .max((0.45 - s.joy).max(0.) * 0.3);
        p.breath = (t * 2.24).sin() * (1. - p.sleep) + (t * 1.48).sin() * p.sleep;
        let nod = (t * 1.45).sin() * 2.4 * amp;
        let roll_target = (-4. + nod + p.gaze[0] * 6.5) * (1. - p.sleep)
            + if act == Listen {
                12. * (a * 1.55).cos() * amp
            } else {
                0.
            }
            + p.pet * (t * 4.3).sin() * 10.
            + p.wash * 9.
            - p.sleep * 8.
            + p.hang * 7. * p.wind
            + p.walk * (p.stride).sin() * 3.;
        p.head_roll = self
            .roll
            .advance(roll_target, 2.3, 0.78, dt)
            .clamp(-19., 19.);
        p.pitch = approach(
            p.pitch,
            p.gaze[1] * 0.42 + p.read * 0.7 + p.eat * (0.48 + (t * 10.).sin() * 0.25)
                - p.yawn * 0.54,
            9.,
            dt,
        );
        let accel = ((s.vx - self.last_vx) / 350.).clamp(-1., 1.);
        let impact = ((self.last_vy - s.vy) / 600.).clamp(-1., 1.);
        self.last_vx = s.vx;
        self.last_vy = s.vy;
        self.flick += dt;
        if self.elapsed >= self.flick_at {
            self.flick = 0.;
            self.flick_side = (noise(&mut self.seed) * 2.) as usize;
            self.flick_at = self.elapsed + 2.5 + noise(&mut self.seed) * 6.;
        }
        for i in 0..2 {
            let twist = if i == self.flick_side {
                pulse(self.flick, 0.09, 0.115) * 16. - pulse(self.flick, 0.21, 0.09) * 6.
            } else {
                0.
            };
            let side = 2. * i as f32 - 1.;
            let aim = twist * amp
                + p.sleep * 32.
                + p.lie * 11.
                + p.happy * 12.
                + p.hang * 9.
                + p.compression * 19.
                + p.velocity * 8.
                + (t * 2. + i as f32 * 1.5).sin() * 2. * amp
                + side * (p.gaze[0] * 5. - accel * 25.)
                - p.surprise * 4.
                + impact * 15.;
            p.ears[i] = self.ears[i].advance(aim, 4.6, 0.49, dt).clamp(-13., 57.);
        }
        let drift = (p.head_roll - self.old_roll) * 6.;
        self.old_roll = p.head_roll;
        p.lantern = self
            .light
            .advance(
                -p.wind * 16. - drift + accel * 18. + (t * 2.7).sin() * 4.3 * amp - p.sleep * 7.
                    + p.walk * (p.stride * 2.).cos() * 6.,
                2.45,
                0.42,
                dt,
            )
            .clamp(-31., 37.);
        let wag = ((t * 1.75).sin() * 0.62 + (t * 2.62 + 0.8).sin() * 0.28) * (1. - p.sleep) * amp
            + p.pet * (t * 6.7).sin() * 0.7
            + p.walk * (p.stride - 0.8).cos() * 0.43
            + p.sleep * (t * 1.42).cos() * 0.14
            + p.velocity * 0.68;
        p.wag = self.tail.advance(wag, 2., 0.66, dt).clamp(-1.45, 1.45);
        *p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn springs_stay_bounded_through_pauses_and_fast_drags() {
        let mut rig = Animator::new(91);
        for i in 0..2500 {
            let p = rig.frame(
                Signal {
                    time: i as f32,
                    act: if i % 2 == 0 { Act::Sleep } else { Act::Air },
                    vy: if i % 3 == 0 { 2000. } else { -2000. },
                    vx: (i as f32).sin() * 2500.,
                    ..Signal::default()
                },
                if i % 7 == 0 { 5. } else { 0.016 },
            );
            assert!(p.ears.iter().all(|x| x.is_finite() && x.abs() < 60.));
            assert!(p.lantern.is_finite() && p.head_roll.abs() <= 19.);
        }
    }
}
