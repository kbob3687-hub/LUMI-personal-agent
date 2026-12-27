//! Explicit test switches. These never open a real profile or observe any
//! other app. Output contains only metrics for this process and its own DIBs.
use super::*;
use serde_json::{Value, json};
use std::{
    fs,
    mem::{size_of, zeroed},
    path::Path,
};
use windows_sys::Win32::System::{ProcessStatus::*, Threading::*};

const STAGES: usize = 48;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scenario {
    Clock,
    Day,
    Economy,
    Nap,
    Panels,
}
impl Scenario {
    fn name(self) -> &'static str {
        match self {
            Self::Clock => "clock",
            Self::Day => "day",
            Self::Economy => "economy",
            Self::Nap => "nap",
            Self::Panels => "panels",
        }
    }
}

pub(super) struct Check {
    pub soak: bool,
    scenario: Scenario,
    warm_resources: Option<(u32, u32, u32)>,
    idle_resources: Option<(u32, u32, u32)>,
    pub renders: u64,
    pub portraits: u64,
    limit: f64,
    step: usize,
    frames: u64,
    next_sample: f64,
    samples: Vec<Value>,
    actions: std::collections::BTreeSet<&'static str>,
    next: f64,
    output: String,
    initial_cpu: f64,
    cores: usize,
}
fn metrics() -> (f64, u32, u32, u32, usize) {
    // SAFETY: all calls concern the current process pseudo-handle only.
    unsafe {
        let p = GetCurrentProcess();
        let (mut created, mut exit, mut kernel, mut user): (
            FILETIME,
            FILETIME,
            FILETIME,
            FILETIME,
        ) = zeroed();
        GetProcessTimes(p, &mut created, &mut exit, &mut kernel, &mut user);
        let file = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
        let mut count = 0;
        GetProcessHandleCount(p, &mut count);
        let mut mem: PROCESS_MEMORY_COUNTERS = zeroed();
        mem.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        K32GetProcessMemoryInfo(p, &mut mem, mem.cb);
        (
            (file(kernel) + file(user)) as f64 / 1e7,
            GetGuiResources(p, GR_GDIOBJECTS),
            GetGuiResources(p, GR_USEROBJECTS),
            count,
            mem.WorkingSetSize,
        )
    }
}
impl Check {
    pub fn from_args() -> Result<Option<Self>, &'static str> {
        Self::parse(std::env::args_os())
    }
    pub(super) fn parse(
        mut args: impl Iterator<Item = std::ffi::OsString>,
    ) -> Result<Option<Self>, &'static str> {
        let _ = args.next();
        let Some(first) = args.next() else {
            return Ok(None);
        };
        let soak = first == "--soak";
        if !soak && first != "--verify" {
            return Ok(None);
        }
        let limit = if soak {
            args.next()
                .and_then(|v| v.to_str()?.parse::<u32>().ok())
                .unwrap_or(180)
                .clamp(10, 86400) as f64
        } else {
            45.
        };
        let scenario = if soak {
            match args.next().as_deref().and_then(|v| v.to_str()) {
                None | Some("clock") => Scenario::Clock,
                Some("day") => Scenario::Day,
                Some("economy") => Scenario::Economy,
                Some("nap") => Scenario::Nap,
                Some("panels") => Scenario::Panels,
                _ => return Err("测试场景可选 clock / day / economy / nap / panels。"),
            }
        } else {
            Scenario::Clock
        };
        fs::create_dir_all(".qa").map_err(|_| "无法创建测试输出。")?;
        let output = if soak {
            format!(".qa/soak-{}.json", std::process::id())
        } else {
            ".qa/verification.json".into()
        };
        Ok(Some(Self {
            soak,
            scenario,
            warm_resources: None,
            idle_resources: None,
            renders: 0,
            portraits: 0,
            limit,
            step: 0,
            frames: 0,
            next_sample: 0.,
            samples: vec![],
            actions: Default::default(),
            next: 1.,
            output,
            initial_cpu: metrics().0,
            cores: std::thread::available_parallelism().map_or(1, usize::from),
        }))
    }
    pub fn conditions(&self, env: &mut Environment, battery: &mut bool) {
        if self.scenario != Scenario::Clock {
            env.night = self.scenario == Scenario::Nap;
            *battery = self.scenario == Scenario::Economy;
        }
    }
    fn sample(&mut self, t: f64) {
        let (cpu, gdi, user, handles, bytes) = metrics();
        self.samples.push(
            json!({"seconds":t,"ticks":self.frames,"process_cpu_seconds":cpu-self.initial_cpu,
            "gdi":gdi,"user":user,"handles":handles,"working_set_bytes":bytes}),
        );
        // Keep long reports small and bound the I/O overhead of rewriting
        // a crash-readable progress file during an overnight run.
        self.next_sample = t + if !self.soak {
            1.
        } else if self.limit > 3600. && t >= 180. {
            300.
        } else {
            15.
        };
    }
    fn click(app: &App, op: Op) -> Result<(), &'static str> {
        if app.panel.as_ref().is_none_or(|p| !p.stage_click(op)) {
            return Err("未找到测试按钮。");
        }
        Ok(())
    }
    /// Only exercise our own window's queue. No input injection, cursor
    /// repositioning, physical capture, or reading another window's pixels.
    fn mouse(app: &App, message: u32, x: f32, y: f32) -> Result<(), &'static str> {
        let component = |n: f32| (n * app.env.scale).round() as i16 as u16 as isize;
        let lp = component(art::FOOT_X + x) | (component(art::FOOT_Y + y) << 16);
        if unsafe { PostMessageW(app.windows.pet, message, 0, lp) } == 0 {
            return Err("无法发送本窗口手势。");
        }
        Ok(())
    }
    fn tap(app: &App, x: f32, y: f32) -> Result<(), &'static str> {
        Self::mouse(app, WM_LBUTTONDOWN, x, y)?;
        Self::mouse(app, WM_LBUTTONUP, x, y)
    }
    fn snapshot(app: &App, file: &str) -> Result<(), &'static str> {
        app.pet
            .as_ref()
            .ok_or("透明层缺失。")?
            .png(Path::new(file), false)
            .map_err(|_| "角色帧导出失败。")
    }
    fn panel(app: &App, page: Page, file: &str) -> Result<(), &'static str> {
        if app.ui.page != page {
            return Err("界面未进入预期页面。");
        }
        app.panel
            .as_ref()
            .ok_or("未打开小屋。")?
            .save(Path::new(file))
            .map_err(|_| "面板渲染失败。")
    }
    pub fn step(&mut self, app: &mut App, t: f64) -> Result<(), &'static str> {
        self.frames += 1;
        self.actions.insert(app.world.act().label());
        if app.vault.is_some() || app.data.learning.access().active() || app.provider.is_some() {
            return Err("验证环境意外访问真实数据源。");
        }
        if t >= self.next_sample {
            self.sample(t);
            if self.soak {
                self.report(app, false)?;
            }
        }
        if self.soak {
            if t >= self.limit {
                app.close();
                app.quit = true;
                return Ok(());
            }
            if self.scenario == Scenario::Nap && self.step == 0 {
                app.world.interact(&mut app.data.life, Act::Sleep);
                self.step += 1;
            }
            if self.scenario == Scenario::Panels && t >= self.next {
                self.next = t + 0.31;
                let length = Page::ALL.len() + 1;
                let phase = self.step % length;
                let cycle = self.step / length;
                if let Some(&page) = Page::ALL.get(phase) {
                    if phase == 0 {
                        app.panel = Some(Panel::offscreen(app.windows.panel, app.monitor)?);
                        app.data.options.size = (cycle % 4) as u8;
                        app.next_env = 0.;
                    }
                    app.ui.goto(page);
                    if page == Page::Models {
                        app.ui.draft = Mode::Local;
                    }
                    if page == Page::Atlas && !cycle.is_multiple_of(3) {
                        let k = (cycle / 3) % lumi::letters::LETTERS.len();
                        app.ui.letter = Some(if cycle % 3 == 1 { 0 } else { k });
                    }
                    app.refresh_panel();
                    if app.panel.is_none() || unsafe { IsWindowVisible(app.windows.panel) } != 0 {
                        return Err("后台面板资源测试未能保持隐藏。");
                    }
                } else {
                    app.close();
                    let (_, gdi, user, handles, _) = metrics();
                    let values = (gdi, user, handles);
                    self.idle_resources = Some(values);
                    if cycle >= 3 && self.warm_resources.is_none() {
                        self.warm_resources = Some(values);
                    }
                    let act =
                        [Act::Hunt, Act::Snack, Act::Crouch, Act::Study, Act::Wave][cycle % 5];
                    app.world.interact(&mut app.data.life, act);
                }
                self.step += 1;
            }
            return Ok(());
        }
        if t > self.limit {
            return Err("原生验收超时。");
        }
        if t < self.next {
            return Ok(());
        }
        self.next = t + 0.44;
        match self.step {
            0 => {
                let mut rect: RECT = unsafe { zeroed() };
                let ok = unsafe { GetWindowRect(app.windows.pet, &mut rect) };
                if ok == 0 || rect.right - rect.left <= 1 || rect.bottom <= rect.top {
                    return Err("透明窗口尺寸异常。");
                }
                let style = unsafe { GetWindowLongPtrW(app.windows.pet, GWL_EXSTYLE) } as u32;
                if style & WS_EX_LAYERED == 0 || style & WS_EX_NOACTIVATE == 0 {
                    return Err("窗口属性不正确。");
                }
                Self::snapshot(app, ".qa/live-wave.png")?;
                unsafe {
                    SendMessageW(app.windows.pet, shell::TRAY, 1, WM_LBUTTONUP as isize);
                }
            }
            1 => {
                Self::panel(app, Page::Home, ".qa/live-home.png")?;
                if unsafe { GetForegroundWindow() } == app.windows.panel
                    && (unsafe { GetWindowLongPtrW(app.windows.pet, GWL_EXSTYLE) } as u32
                        & WS_EX_TOPMOST)
                        != 0
                {
                    return Err("角色可能遮挡小屋操作。");
                }
                let mut work = app.monitor.work;
                work.top -= 96.;
                work.bottom += 96.;
                let edge =
                    desktop::ledge(app.windows.panel, work).ok_or("无法读取小屋自身的窗沿。")?;
                if edge.id != app.windows.panel as usize || edge.right - edge.left < 140. {
                    return Err("小屋窗沿尺寸异常。");
                }
                Self::click(app, Op::Play(Act::Snack))?;
                self.next = t + 0.94;
            }
            2 => {
                if app.world.act() != Act::Snack {
                    return Err("喂食动作未触发。");
                }
                Self::snapshot(app, ".qa/live-snack.png")?;
                Self::click(app, Op::Go(Page::Memory))?;
            }
            3 => {
                if !app.panel.as_ref().is_some_and(|p| p.has_cue(Entry::Note)) {
                    return Err("原生输入框未能显示提示文字。");
                }
                app.panel
                    .as_ref()
                    .ok_or("面板缺失。")?
                    .stage_note("验证用的一颗星星");
                Self::click(app, Op::SaveNote)?;
            }
            4 => {
                if app
                    .data
                    .notes
                    .items()
                    .first()
                    .is_none_or(|s| s != "验证用的一颗星星")
                {
                    return Err("本地记忆输入未保存。");
                }
                Self::click(app, Op::Go(Page::Chat))?;
            }
            5 => Self::click(app, Op::Prompt("讲个故事"))?,
            6 => {
                if app.ui.messages.len() != 2 {
                    return Err("离线聊天未成功。");
                }
                Self::panel(app, Page::Chat, ".qa/live-chat.png")?;
                Self::click(app, Op::Go(Page::Prediction))?;
            }
            7 => {
                Self::panel(app, Page::Prediction, ".qa/live-prediction.png")?;
                Self::click(app, Op::Go(Page::Settings))?;
            }
            8 => {
                Self::panel(app, Page::Settings, ".qa/live-settings.png")?;
                Self::click(app, Op::Size(2))?;
            }
            9 => {
                if app.data.options.size != 2 {
                    return Err("大小设置失效。");
                }
                app.close();
                app.world.interact(&mut app.data.life, Act::Crouch);
                self.next = t + 0.5;
            }
            10 => {
                Self::snapshot(app, ".qa/live-jump.png")?;
                if (unsafe { GetWindowLongPtrW(app.windows.pet, GWL_EXSTYLE) } as u32
                    & WS_EX_TOPMOST)
                    == 0
                {
                    return Err("关闭小屋后置顶状态未恢复。");
                }
                if !self.actions.contains(Act::Air.label()) {
                    return Err("未进入腾空状态。");
                }
                self.next = t + 1.25;
            }
            11 => {
                if !self.actions.contains(Act::Land.label()) {
                    return Err("未进入落地状态。");
                }
                app.world.interact(&mut app.data.life, Act::Sleep);
                self.next = t + 1.35;
            }
            12 => {
                Self::snapshot(app, ".qa/live-sleep.png")?;
                Self::tap(app, 0., -88.)?;
                self.next = t + 0.73;
            }
            13 => {
                if app.panel.is_some() || app.quick.is_none() {
                    return Err("单击没有就地打开快速输入。");
                }
                if app.world.act() != Act::Stretch {
                    return Err("唤醒手势失效。");
                }
                Self::tap(app, 124. * app.frame.tail_side.signum(), -92.)?;
                self.next = t + 1.05;
            }
            14 => {
                if app.world.act() != Act::Hunt {
                    return Err("尾巴手势失效。");
                }
                Self::snapshot(app, ".qa/live-hunt.png")?;
                Self::tap(app, 0., -68.)?;
            }
            15 => {
                if app.world.act() != Act::Wave {
                    return Err("铃铛手势失效。");
                }
                Self::mouse(app, WM_LBUTTONDOWN, 0., -135.)?;
                Self::mouse(app, WM_MOUSEMOVE, -62., -220.)?;
            }
            16 => {
                if app.world.act() != Act::Held || app.drag.is_none() {
                    return Err("未进入抱起状态。");
                }
                Self::snapshot(app, ".qa/live-held.png")?;
                Self::mouse(app, WM_LBUTTONUP, 0., -135.)?;
                self.next = t + 1.0;
            }
            17 => {
                if app.drag.is_some() || !app.world.act().grounded() || app.quick.is_some() {
                    return Err("松手后没有落地。");
                }
                app.handle(Op::Toggle(Switch::Pass));
            }
            18 => {
                let style = unsafe { GetWindowLongPtrW(app.windows.pet, GWL_EXSTYLE) } as u32;
                if app.windows.tray_ok && style & WS_EX_TRANSPARENT == 0 {
                    return Err("鼠标穿透没有启用。");
                }
                if app.ui.pass {
                    app.handle(Op::Toggle(Switch::Pass));
                }
                Self::mouse(app, WM_LBUTTONDBLCLK, 0., -134.)?;
                Self::mouse(app, WM_LBUTTONUP, 0., -134.)?;
            }
            19 => {
                if app.panel.is_some() || app.quick.is_none() {
                    return Err("双击时应保持轻量对话。");
                }
                app.collapse();
                app.handle(Op::Hide);
            }
            20 => {
                if app.windows.tray_ok
                    && (app.shown || unsafe { IsWindowVisible(app.windows.pet) } != 0)
                {
                    return Err("隐藏操作没有生效。");
                }
                app.handle(Op::Home);
            }
            21 => {
                if !app.shown || unsafe { IsWindowVisible(app.windows.pet) } == 0 || app.ui.pass {
                    return Err("桌面宠物未能恢复。");
                }
                app.open(Page::Home);
                Self::click(app, Op::Go(Page::Atlas))?;
            }
            22 => {
                Self::panel(app, Page::Atlas, ".qa/live-atlas.png")?;
                Self::click(app, Op::Chapter(2))?;
            }
            23 => {
                if app.ui.chapter != Some(2) {
                    return Err("星图选页失败。");
                }
                Self::click(app, Op::Play(Act::Study))?;
            }
            24 => {
                if app.world.act() != Act::Study {
                    return Err("星图交互未触发动作。");
                }
                Self::click(app, Op::Go(Page::Models))?;
            }
            25 => {
                Self::panel(app, Page::Models, ".qa/live-models.png")?;
                Self::click(app, Op::Mode(Mode::Local))?;
            }
            26 => {
                if app.ui.draft != Mode::Local
                    || app.ui.mode != Mode::Offline
                    || !app.panel.as_ref().is_some_and(|p| p.has_cue(Entry::Model))
                {
                    return Err("本机模型配置界面异常。");
                }
                Self::click(app, Op::Go(Page::Atlas))?;
            }
            27 => {
                Self::click(app, Op::Letter(Some(0)))?;
            }
            28 => {
                if app.ui.letter != Some(0) {
                    return Err("第一封信没有打开。");
                }
                Self::panel(app, Page::Atlas, ".qa/live-letter.png")?;
                Self::click(app, Op::Wear(lumi::letters::Pin::Keep(0)))?;
            }
            29 => {
                if app.data.life.pin != lumi::letters::Pin::Keep(0) || app.frame.pin != Some(0) {
                    return Err("领针没有出现在桌宠上。");
                }
                Self::snapshot(app, ".qa/live-pin.png")?;
                Self::click(app, Op::Letter(Some(1)))?;
            }
            30 => {
                let locked = Op::Wear(lumi::letters::Pin::Keep(1));
                if app.ui.letter != Some(1)
                    || app.panel.as_ref().is_some_and(|p| p.stage_click(locked))
                {
                    return Err("尚未寄到的领针可以使用。");
                }
                Self::panel(app, Page::Atlas, ".qa/live-unopened.png")?;
                Self::click(app, Op::Wear(lumi::letters::Pin::Plain))?;
            }
            31 => {
                if app.frame.pin.is_some() || app.data.life.pin != lumi::letters::Pin::Plain {
                    return Err("只留铃铛设置没有生效。");
                }
                Self::click(app, Op::Letter(None))?;
            }
            32 => {
                if app.ui.letter.is_some() || app.ui.page != Page::Atlas {
                    return Err("未能从来信返回星图。");
                }
                app.close();
                app.handle(Op::Size(1));
                Self::tap(app, 0., -122.)?;
            }
            33 => {
                let q = app.quick.as_ref().ok_or("迷你聊天未打开。")?;
                if !app.world.typing
                    || app.panel.is_some()
                    || unsafe { IsWindowVisible(q.hwnd()) } == 0
                {
                    return Err("输入时不应打开管理面板。");
                }
                let s = app.speech.as_ref().ok_or("没有显示问候气泡。")?;
                let flags = unsafe { GetWindowLongPtrW(s.hwnd(), GWL_EXSTYLE) } as u32;
                if flags & (WS_EX_NOACTIVATE | WS_EX_TRANSPARENT)
                    != (WS_EX_NOACTIVATE | WS_EX_TRANSPARENT)
                {
                    return Err("气泡会遮挡鼠标或抢焦点。");
                }
                s.snapshot(Path::new(".qa/live-hello.png"))
                    .map_err(|_| "导出问候失败。")?;
                q.stage("陪我散步", Path::new(".qa/live-quick.png"))?;
                let edit = q.edit;
                let mut key: MSG = unsafe { zeroed() };
                key.hwnd = edit;
                key.message = WM_KEYDOWN;
                unsafe {
                    SendMessageW(edit, WM_IME_STARTCOMPOSITION, 0, 0);
                    for vk in [VK_RETURN, VK_ESCAPE] {
                        key.wParam = vk as usize;
                        if !shell::composing(edit) || app.quick_event(&key) {
                            return Err("选词时截获了输入法按键。");
                        }
                    }
                    SendMessageW(edit, WM_IME_ENDCOMPOSITION, 0, 0);
                    if shell::composing(edit) {
                        return Err("输入法未回到普通键入。");
                    }
                    PostMessageW(edit, WM_KEYDOWN, VK_RETURN as usize, 0);
                }
            }
            34 => {
                if app.world.act() != Act::Walk
                    || app.quick.is_some()
                    || app.world.typing
                    || app.panel.is_some()
                {
                    return Err("输入框回车发送失败。");
                }
                app.speech
                    .as_ref()
                    .ok_or("未显示本地聊天回复。")?
                    .snapshot(Path::new(".qa/live-bubble.png"))
                    .map_err(|_| "导出回复失败。")?;
                Self::snapshot(app, ".qa/live-walk.png")?;
                app.handle(Op::Side);
                self.next = t + 1.45;
            }
            35 => {
                if app.world.side() == 0. || app.frame.side == 0. {
                    return Err("未停在屏幕边缘。");
                }
                Self::snapshot(app, ".qa/live-side.png")?;
                Self::tap(app, 0., -120.)?;
            }
            36 => {
                let q = app.quick.as_ref().ok_or("贴边时未打开输入。")?;
                q.stage("跳下来", Path::new(".qa/live-side-quick.png"))?;
                let pack = |v: f32| {
                    (v * Anchor::scale_for(app.env.area, app.monitor.dpi)).round() as isize
                };
                let pos = (pack(23.) << 16) | pack(229.);
                unsafe {
                    PostMessageW(q.hwnd(), WM_LBUTTONDOWN, 1, pos);
                    PostMessageW(q.hwnd(), WM_LBUTTONUP, 0, pos);
                }
                self.next = t + 1.45;
            }
            37 => {
                if app.quick.is_some()
                    || app.world.side() != 0.
                    || app.world.y != app.env.area.bottom
                {
                    return Err("从边缘跳回任务栏失败。");
                }
                Self::tap(app, 0., -120.)?;
            }
            38 => {
                let q = app.quick.as_ref().ok_or("快速输入重开失败。")?;
                unsafe {
                    PostMessageW(q.edit, WM_KEYDOWN, VK_ESCAPE as usize, 0);
                }
            }
            39 => {
                if app.quick.is_some() || app.speech.is_some() {
                    return Err("Esc 没有收起对话。");
                }
                app.handle(Op::Toggle(Switch::Quiet));
                Self::tap(app, 0., -126.)?;
            }
            40 => {
                if app.speech.is_some() {
                    return Err("安静模式显示了自发气泡。");
                }
                let q = app.quick.as_ref().ok_or("安静模式仍应允许主动聊天。")?;
                q.stage("记住 夜空是蓝色", Path::new(".qa/live-quick-note.png"))?;
                unsafe {
                    PostMessageW(q.edit, WM_KEYDOWN, VK_RETURN as usize, 0);
                }
            }
            41 => {
                if !app
                    .data
                    .notes
                    .items()
                    .iter()
                    .any(|note| note.contains("夜空是蓝色"))
                    || app.speech.is_none()
                    || app.panel.is_some()
                {
                    return Err("桌面记忆没有进入同一本记忆册。");
                }
                Self::tap(app, 0., -126.)?;
            }
            42 => {
                let q = app.quick.as_ref().ok_or("测试失焦前没有编辑器。")?;
                unsafe {
                    ShowWindow(q.hwnd(), SW_HIDE);
                    PostMessageW(q.hwnd(), shell::BLUR, 0, 0);
                }
            }
            43 => {
                if app.quick.is_some()
                    || app.world.typing
                    || app.speech.is_some()
                    || app.panel.is_some()
                {
                    return Err("失焦后未能恢复独立生活。");
                }
                app.handle(Op::Toggle(Switch::Quiet));
                Self::mouse(app, WM_LBUTTONDOWN, 0., -120.)?;
            }
            44 => {
                let offset = app.drag.as_ref().ok_or("未按下角色。")?.offset;
                let p = [
                    app.env.area.left + 30. * app.env.scale + offset[0],
                    app.env.ceiling() + (app.env.area.bottom - app.env.ceiling()) * 0.5 + offset[1],
                ];
                app.continue_press(p, true);
                if app.world.act() != Act::Held || app.quick.is_some() {
                    return Err("光标快速移出角色后未跟上。");
                }
            }
            45 => {
                let p = app.drag.as_ref().ok_or("未维持拖动。")?.last;
                app.continue_press(p, false);
                app.flush(false);
                if app.data.options.dock != Some(lumi::journal::Dock::Left(50))
                    || app.drag.is_some()
                {
                    return Err("跨越透明区域松手后未能靠边。");
                }
            }
            46 => {
                Self::snapshot(app, ".qa/live-left.png")?;
                app.handle(Op::Home);
                app.flush(false);
            }
            47 => {
                if app.data.options.dock.is_some() || app.world.side() != 0. || app.quick.is_some()
                {
                    return Err("找回动作未解除停靠。");
                }
                app.quit = true;
            }
            _ => (),
        }
        self.step += 1;
        Ok(())
    }
    fn report(&self, app: &App, success: bool) -> Result<(), &'static str> {
        let elapsed = app.now();
        let (cpu, gdi, user, handles, bytes) = metrics();
        let report = json!({"version":env!("CARGO_PKG_VERSION"),"complete":success,"soak":self.soak,
            "seconds":elapsed,"logical_cpus":self.cores,"ticks":self.frames,"stages":self.step,
            "scenario":self.scenario.name(),"renders":self.renders,"portrait_updates":self.portraits,"battery_mode":app.battery,
            "companion_seconds":app.data.life.awake_seconds,"letters":lumi::letters::latest(app.data.life.awake_seconds)+1,"visible_pin":app.frame.pin,
            "panel_cycles":if self.scenario==Scenario::Panels{self.step/(Page::ALL.len()+1)}else{0},
            "warm_closed_gdi_user_handles":self.warm_resources,"latest_closed_gdi_user_handles":self.idle_resources,
            "process_cpu_percent_of_machine":100.*(cpu-self.initial_cpu)/elapsed.max(0.001)/self.cores as f64,
            "working_set_bytes":bytes,"gdi":gdi,"user":user,"handles":handles,"actions":self.actions,
            "tray_created":app.windows.tray_ok,"real_profile":false,"dpi":app.monitor.dpi,"default_learning":app.data.learning.access().active(),
            "samples":self.samples});
        fs::write(&self.output, serde_json::to_vec_pretty(&report).unwrap())
            .map_err(|_| "无法写入验收结果。")
    }
    pub fn finish(mut self, app: &App, ok: bool) -> Result<(), &'static str> {
        self.sample(app.now());
        self.report(
            app,
            ok && if self.soak {
                app.now() >= self.limit
            } else {
                self.step == STAGES
            },
        )
    }
}
