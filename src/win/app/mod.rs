mod actions;
mod events;
mod nearby;
#[cfg(test)]
mod reel;
mod verify;
use super::{
    book::{self, Entry, Op, Page, Panel, State, Switch},
    desktop::{self, LocalClock, Monitor},
    network,
    shell::{self, Windows},
    surface::Surface,
    vault::Vault,
    whisper::{Quick, Speech},
};
use lumi::{
    art,
    bubbles::{self, Anchor, Voice},
    chat::{self, Mode, Provider},
    habitat::{Environment, World},
    journal::Journal,
    motion::{Act, Animator, Pose},
};
use std::{
    ptr::null_mut,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::{
    Foundation::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
use zeroize::Zeroizing;

struct Drag {
    origin: [f32; 2],
    offset: [f32; 2],
    last: [f32; 2],
    at: Instant,
    held: bool,
    velocity: [f32; 2],
}
struct Pending {
    nearby: bool,
    reply: Receiver<Result<String, &'static str>>,
    cancel: Arc<AtomicBool>,
}
impl Drop for Pending {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}
struct App {
    // Panel drops before Windows. No callbacks own a borrow of App.
    panel: Option<Panel>,
    quick: Option<Quick>,
    speech: Option<Speech>,
    voice: Voice,
    windows: Windows,
    vault: Option<Vault>,
    data: Journal,
    ui: State,
    world: World,
    env: Environment,
    rig: Animator,
    frame: Pose,
    pet: Option<Surface>,
    renderer: art::Renderer,
    monitor: Monitor,
    clock: LocalClock,
    drag: Option<Drag>,
    pressed: Option<Op>,
    provider: Option<Arc<Provider>>,
    pending: Option<Pending>,
    started: Instant,
    last_frame: Instant,
    next_frame: f64,
    next_env: f64,
    next_clock: f64,
    next_sample: f64,
    next_panel: f64,
    next_portrait: f64,
    next_save: f64,
    notice_end: f64,
    last_slot: Option<usize>,
    slot_start: f64,
    shown: bool,
    covered: bool,
    battery: bool,
    reshow: bool,
    dirty: bool,
    timer: u32,
    quit: bool,
    avoid_save: bool,
    verification: Option<verify::Check>,
}
pub(super) fn run() -> Result<(), &'static str> {
    desktop::enable_dpi();
    let verification = verify::Check::from_args()?;
    let _instance = if verification.is_none() {
        let Some(guard) = shell::Instance::acquire()? else {
            Windows::existing();
            return Ok(());
        };
        Some(guard)
    } else {
        None
    };
    let mut vault = if verification.is_some() {
        None
    } else {
        Some(Vault::personal()?)
    };
    let mut data = Journal::default();
    if let Some(store) = &mut vault {
        match store.load() {
            Ok(j) => data = j,
            Err(m) => shell::error(null_mut(), m),
        }
    }
    let mut app = prepare(verification, vault, data)?;
    app.windows.float(app.data.options.topmost);
    if !app.is_soak() {
        app.windows.tray(true);
    }
    app.tick()?;
    if std::env::args_os().any(|x| x == "--panel") && app.verification.is_none() {
        app.open(Page::Home);
    }
    let r = app.pump();
    if !app.avoid_save {
        app.flush(false);
    }
    app.pending = None;
    if let Some(check) = app.verification.take() {
        check.finish(&app, r.is_ok())?;
    }
    r
}

fn prepare(
    verification: Option<verify::Check>,
    vault: Option<Vault>,
    mut data: Journal,
) -> Result<App, &'static str> {
    let windows = Windows::create(verification.is_some())?;
    let monitor = desktop::monitor_at([0., 0.]);
    let clock = LocalClock::now();
    let env = Environment {
        area: monitor.work,
        night: clock.night(),
        quiet: data.options.quiet,
        reduced: data.options.reduced,
        scale: data.options.scale(monitor.dpi),
        ..Default::default()
    };
    let seed = if verification.is_some() {
        17
    } else {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos()
    };
    let mut world = World::new(env, seed);
    if let Some(dock) = data.options.dock {
        world.restore_dock(env, dock);
    }
    let mut rig = Animator::new(seed ^ 0x5196);
    world.tick(&mut data.life, env, 0.01);
    let frame = rig.frame(world.signal(&data.life, env), 0.13);
    let now = Instant::now();
    Ok(App {
        panel: None,
        quick: None,
        speech: None,
        voice: Voice::default(),
        windows,
        vault,
        data,
        ui: State::default(),
        world,
        env,
        rig,
        frame,
        pet: None,
        renderer: art::Renderer::default(),
        monitor,
        clock,
        drag: None,
        pressed: None,
        provider: None,
        pending: None,
        started: now,
        last_frame: now,
        next_frame: 0.,
        next_env: 0.,
        next_clock: 0.,
        next_sample: 0.,
        next_panel: 0.,
        next_portrait: 0.,
        next_save: 90.,
        notice_end: 0.,
        last_slot: None,
        slot_start: 0.,
        shown: false,
        covered: false,
        battery: false,
        reshow: true,
        dirty: false,
        timer: 0,
        quit: false,
        avoid_save: false,
        verification,
    })
}

impl App {
    fn is_soak(&self) -> bool {
        self.verification.as_ref().is_some_and(|v| v.soak)
    }
    fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }
    fn notify(&mut self, message: impl Into<String>, error: bool) {
        self.ui.notice = message.into();
        self.ui.error = error;
        self.notice_end = self.now() + if error { 9. } else { 4. };
        self.dirty = true;
    }
    fn flush(&mut self, force: bool) {
        if self.world.act() != Act::Held {
            self.data.options.dock = self.world.dock();
        }
        self.next_save = self.now() + 90.;
        if !force && self.avoid_save {
            return;
        }
        if force {
            self.avoid_save = false;
        }
        if let Some(v) = &self.vault
            && let Err(e) = v.save(&self.data)
        {
            self.notify(e, true);
            if force {
                shell::error(self.windows.panel, e);
            }
        }
    }
    fn restack(&self) {
        if self.panel.is_some() && unsafe { GetForegroundWindow() } == self.windows.panel {
            self.windows.behind_panel();
        } else {
            self.windows.float(self.data.options.topmost);
        }
    }
    fn open(&mut self, page: Page) {
        self.collapse();
        self.speech = None;
        self.ui.goto(page);
        if let Some(panel) = &self.panel {
            panel.bring_forward();
        } else {
            match Panel::new(self.windows.panel, self.monitor) {
                Ok(panel) => self.panel = Some(panel),
                Err(e) => {
                    shell::error(self.windows.pet, e);
                    return;
                }
            };
        }
        self.dirty = true;
        self.refresh_panel();
        self.restack();
    }
    fn close(&mut self) {
        self.panel = None;
        self.restack();
        self.ui.hover = None;
        self.ui.focus = None;
        self.ui.notice.clear();
        self.ui.editing_list = false;
    }
    fn refresh_panel(&mut self) {
        self.dirty = false;
        self.next_panel = self.now() + if self.ui.page == Page::Home { 1.4 } else { 2. };
        self.next_portrait = self.now() + 0.045;
        let Some(panel) = &mut self.panel else {
            return;
        };
        let v = book::View {
            data: &self.data,
            world: &self.world,
            frame: self.frame,
            time: self.clock,
            ui: &self.ui,
        };
        if let Err(e) = panel.present(&v) {
            self.panel = None;
            shell::error(self.windows.pet, e);
        }
    }
    fn schedule(&mut self, interval: u32) -> Result<(), &'static str> {
        if interval != self.timer {
            let id = unsafe { SetTimer(self.windows.pet, 1, interval, None) };
            if id == 0 {
                return Err("无法建立动画计时器。");
            }
            self.timer = interval;
        }
        Ok(())
    }
    fn frame_interval(&self) -> u32 {
        let economy = self.data.options.economy || self.battery;
        if self.ui.hidden || self.covered {
            return if self.panel.is_some() || self.pending.is_some() {
                120
            } else {
                400
            };
        }
        if self
            .speech
            .as_ref()
            .is_some_and(|s| s.animating(self.now()))
        {
            return if economy { 40 } else { 24 };
        }
        if self.drag.is_some() {
            return if economy { 24 } else { 15 };
        }
        if self.world.age < 0.72 {
            return if economy { 40 } else { 20 };
        }
        match self.world.act() {
            Act::Sleep => {
                if economy {
                    300
                } else {
                    196
                }
            }
            Act::Lounge if !self.world.pinned_sleep() => {
                if economy {
                    169
                } else {
                    108
                }
            }
            Act::Sit | Act::Study if self.world.focus < 0.5 => {
                if economy {
                    129
                } else {
                    82
                }
            }
            Act::Air | Act::Land | Act::Follow | Act::Held | Act::Walk | Act::Crouch => {
                if economy {
                    31
                } else {
                    16
                }
            }
            _ => {
                if economy {
                    58
                } else {
                    33
                }
            }
        }
    }
    fn refresh_env(&mut self, now: f64) {
        let opts = &self.data.options;
        if now >= self.next_clock {
            self.clock = LocalClock::now();
            self.battery = desktop::battery();
            self.next_clock = now + 10.;
            self.monitor = desktop::monitor_at([self.world.x, self.world.y - 10.]);
        }
        self.env.area = self.monitor.work;
        self.env.scale = opts
            .scale(self.monitor.dpi)
            .min((self.env.area.height() / 321.).max(0.1))
            .min((self.env.area.width() / 385.).max(0.1));
        self.env.night = self.clock.night();
        self.env.quiet = opts.quiet;
        self.env.reduced = opts.reduced;
        if let Some(check) = self.verification.as_ref() {
            check.conditions(&mut self.env, &mut self.battery);
            self.env.edge = None;
            self.covered = false;
            self.next_env = now + 0.24;
            return;
        }
        let needs_geometry = !self.ui.hidden && (opts.perch || opts.hide_fullscreen);
        let may_learn = self.data.learning.access().active() && !self.ui.hidden && !self.covered;
        let fg = if needs_geometry || may_learn {
            desktop::foreground()
        } else {
            null_mut()
        };
        let own = fg == self.windows.pet
            || fg == self.windows.panel
            || self.quick.as_ref().is_some_and(|q| q.hwnd() == fg);
        self.covered = opts.hide_fullscreen
            && !own
            && desktop::fullscreen(fg, self.monitor)
            && self.drag.is_none();
        self.env.edge = if opts.perch {
            if own {
                self.world
                    .perch
                    .or(self.env.edge)
                    .and_then(|p| desktop::ledge(p.id as HWND, self.monitor.work))
            } else {
                desktop::ledge(fg, self.monitor.work)
            }
        } else {
            None
        };
        if self.ui.hidden || self.covered {
            self.data.learning.disconnect();
            self.last_slot = None;
        } else if own && may_learn {
            self.data.learning.inspect(now);
        } else if now >= self.next_sample && may_learn {
            self.next_sample = now + 1.;
            let changed = self.data.learning.poll(now, self.clock.band(), |names| {
                desktop::match_slot(fg, names)
            });
            if changed && self.ui.page == Page::Prediction {
                self.dirty = true;
            }
        }
        if self.last_slot != self.data.learning.current() {
            self.last_slot = self.data.learning.current();
            self.slot_start = now;
            self.dirty |= self.ui.page == Page::Prediction;
        }
        self.env.welcome = self.data.learning.preference(self.clock.band());
        self.env.settled = self.data.learning.access().active()
            && self.last_slot.is_some()
            && now - self.slot_start >= 360.;
        self.next_env = now
            + if self.world.perch.is_some() || self.world.act() == Act::Air {
                0.05
            } else if self.covered || self.ui.hidden {
                0.63
            } else {
                0.33
            };
    }
    fn tick(&mut self) -> Result<(), &'static str> {
        let instant = Instant::now();
        let now = self.now();
        let delta = (instant - self.last_frame)
            .as_secs_f32()
            .clamp(0.0001, 0.50);
        self.last_frame = instant;
        if now >= self.next_env {
            self.refresh_env(now);
        }
        let visible = !self.ui.hidden && !self.covered;
        self.env.pointer =
            if visible && self.data.options.pointer && self.verification.is_none() && !self.ui.pass
            {
                desktop::cursor()
            } else {
                None
            };
        if let Some(drag) = &self.drag
            && drag.held
            && drag.at.elapsed().as_millis() > 90
        {
            self.world.vx = 0.;
            self.world.vy = 0.;
        }
        self.finish_pointer_frame();
        let seconds_before = self.data.life.awake_seconds;
        let before = if self.panel.is_some() && self.ui.page == Page::Atlas {
            let life = &self.data.life;
            let id = self
                .ui
                .chapter
                .unwrap_or_else(|| life.atlas.latest(life.light));
            Some((
                id,
                life.atlas.progress(id, life.light),
                life.atlas.total(life.light),
            ))
        } else {
            None
        };
        let old_action = self.world.act();
        self.world.tick(&mut self.data.life, self.env, delta);
        if self.panel.is_some() && self.ui.page == Page::Home && self.world.act() != old_action {
            self.dirty = true;
        }
        if let Some((id, n, total)) = before {
            let life = &self.data.life;
            let latest = lumi::letters::latest(life.awake_seconds);
            let shown_minutes_changed = self.ui.letter.is_some_and(|page| page > latest)
                && (seconds_before / 60.) as u32 != (life.awake_seconds / 60.) as u32;
            self.dirty |= shown_minutes_changed
                || lumi::letters::latest(seconds_before) != latest
                || (self.ui.letter.is_none()
                    && (n != life.atlas.progress(id, life.light)
                        || total != life.atlas.total(life.light)));
        }
        self.frame = self
            .rig
            .frame(self.world.signal(&self.data.life, self.env), delta);
        if visible && (now >= self.next_frame || self.reshow || !self.shown) {
            self.paint_pet()?;
            self.next_frame = now + (self.frame_interval() as f64 * 0.85 / 1000.);
            self.reshow = false;
        }
        if visible != self.shown {
            if !self.is_soak() {
                unsafe {
                    ShowWindow(
                        self.windows.pet,
                        if visible { SW_SHOWNOACTIVATE } else { SW_HIDE },
                    );
                }
            }
            self.shown = visible;
        }
        let new_letter = lumi::letters::latest(seconds_before)
            != lumi::letters::latest(self.data.life.awake_seconds);
        self.nearby_tick(now, visible, new_letter);
        if let Some(pending) = &self.pending {
            let near = pending.nearby;
            match pending.reply.try_recv() {
                Ok(result) => {
                    self.pending = None;
                    self.received(result, near);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.received(Err("模型服务已中断。"), near);
                }
                Err(mpsc::TryRecvError::Empty) => (),
            }
        }
        if now >= self.notice_end && !self.ui.notice.is_empty() {
            self.ui.notice.clear();
            self.dirty = true;
        }
        if self.panel.is_some()
            && (self.dirty
                || ((self.ui.page == Page::Home || self.ui.page == Page::Prediction)
                    && now >= self.next_panel
                    && unsafe { IsIconic(self.windows.panel) == 0 }))
        {
            self.refresh_panel();
        } else if self.ui.page == Page::Home
            && !self.ui.show_log
            && now >= self.next_portrait
            && let Some(panel) = self.panel.as_mut()
            && unsafe { IsIconic(self.windows.panel) == 0 }
        {
            let active = unsafe { GetActiveWindow() == self.windows.panel };
            self.next_portrait = now
                + if !active {
                    0.25
                } else if self.battery || self.data.options.economy {
                    0.084
                } else {
                    0.044
                };
            if panel.animate(self.frame)
                && let Some(check) = self.verification.as_mut()
            {
                check.portraits += 1;
            }
        }
        if now >= self.next_save {
            self.flush(false);
        }
        if let Some(mut check) = self.verification.take() {
            let r = check.step(self, now);
            self.verification = Some(check);
            r?;
        }
        self.schedule(self.frame_interval())
    }
    fn paint_pet(&mut self) -> Result<(), &'static str> {
        if let Some(check) = self.verification.as_mut() {
            check.renders += 1;
        }
        let scale = self.env.scale;
        let img = self.renderer.paint(self.frame, scale);
        let (w, h) = (img.width() as i32, img.height() as i32);
        if self
            .pet
            .as_ref()
            .is_none_or(|s| s.width != w || s.height != h)
        {
            self.pet = Some(Surface::new(w, h)?);
        }
        let dims = self.pet.as_mut().unwrap();
        dims.copy(img);
        let (x, y) = (
            (self.world.x - art::FOOT_X * scale).round() as i32,
            (self.world.y - art::FOOT_Y * scale).round() as i32,
        );
        if !dims.layer(self.windows.pet, x, y) {
            return Err("Windows 透明合成失败。");
        }
        Ok(())
    }
}
