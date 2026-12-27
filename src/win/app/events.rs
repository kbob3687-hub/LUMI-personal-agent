use super::*;
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;

fn point(l: LPARAM) -> [i32; 2] {
    [(l as i16) as i32, ((l >> 16) as i16) as i32]
}
impl App {
    pub(super) fn pump(&mut self) -> Result<(), &'static str> {
        while !self.quit {
            let mut m: MSG = unsafe { std::mem::zeroed() };
            let state = unsafe { GetMessageW(&mut m, null_mut(), 0, 0) };
            if state == 0 {
                break;
            }
            if state < 0 {
                return Err("Windows 消息循环意外中断。");
            }
            if !self.dispatch(m)? {
                unsafe {
                    TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            if self.dirty && self.panel.is_some() && !self.quit {
                self.refresh_panel();
            }
        }
        unsafe {
            KillTimer(self.windows.pet, 1);
        }
        Ok(())
    }
    pub(super) fn dispatch(&mut self, m: MSG) -> Result<bool, &'static str> {
        let id = m.message;
        let h = m.hwnd;
        if self.quick.is_some() && self.quick_event(&m) {
            return Ok(true);
        }
        if h == self.windows.pet {
            match id {
                WM_TIMER => self.tick()?,
                WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => self.press(self.pointer(&m)),
                WM_MOUSEMOVE if self.drag.is_some() => self.move_pet(self.pointer(&m)),
                WM_LBUTTONUP => self.release(false),
                WM_RBUTTONUP => self.menu(),
                shell::TRAY | shell::TRAY_RELAY => match m.lParam as u32 {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => self.open(Page::Home),
                    WM_RBUTTONUP | WM_CONTEXTMENU => self.menu(),
                    _ => (),
                },
                shell::LOST_CAPTURE => {
                    if unsafe { GetCapture() } != h {
                        self.release(true);
                    }
                }
                shell::RESUME | shell::REFRESH => {
                    self.next_clock = 0.;
                    self.next_env = 0.;
                    self.reshow = true;
                    self.data.learning.disconnect();
                    self.last_slot = None;
                }
                shell::QUIT => self.quit = true,
                shell::WAKE_PANEL => {
                    self.open(Page::Home);
                }
                x if !self.is_soak()
                    && (x == shell::RELOAD_TRAY || (x == self.windows.restart && x != 0)) =>
                {
                    self.windows.tray(true);
                    if !self.windows.tray_ok {
                        self.ui.pass = false;
                        self.ui.hidden = false;
                        self.windows.passthrough(false);
                    }
                }
                _ => return Ok(false),
            }
            return Ok(true);
        }
        if h == self.windows.panel {
            match id {
                shell::REORDER => {
                    self.restack();
                    return Ok(true);
                }
                shell::HIDE_PANEL => {
                    self.close();
                    return Ok(true);
                }
                shell::REFRESH => {
                    // Keep the notebook usable when its monitor is removed.
                    if let Some(panel) = &self.panel {
                        let mut rect: RECT = unsafe { std::mem::zeroed() };
                        unsafe {
                            GetWindowRect(h, &mut rect);
                        }
                        let monitor = desktop::monitor_at([
                            (rect.left + rect.right) as f32 / 2.,
                            (rect.top + rect.bottom) as f32 / 2.,
                        ]);
                        let off_screen = rect.right < monitor.work.left as i32 + 32
                            || rect.left > monitor.work.right as i32 - 32
                            || rect.top > monitor.work.bottom as i32 - 32
                            || rect.bottom < monitor.work.top as i32 + 32;
                        if off_screen || panel.dpi() != monitor.dpi {
                            let page = self.ui.page;
                            self.close();
                            self.open(page);
                        }
                    }
                    return Ok(true);
                }
                WM_MOUSEMOVE | WM_LBUTTONUP | WM_LBUTTONDOWN => {
                    if let Some(panel) = &self.panel {
                        let [x, y] = point(m.lParam);
                        let item = panel.hit(x, y);
                        if id == WM_MOUSEMOVE {
                            if self.ui.hover != item {
                                self.ui.hover = item;
                                self.dirty = true;
                                let mut track = TRACKMOUSEEVENT {
                                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                                    dwFlags: TME_LEAVE,
                                    hwndTrack: h,
                                    dwHoverTime: 0,
                                };
                                unsafe {
                                    TrackMouseEvent(&mut track);
                                }
                            }
                            if item.is_some() {
                                unsafe {
                                    SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                                }
                            }
                        } else if id == WM_LBUTTONDOWN {
                            self.pressed = item;
                            self.ui.focus = None;
                            unsafe {
                                SetFocus(h);
                            }
                        } else if let Some(op) =
                            self.pressed.take().filter(|last| Some(*last) == item)
                        {
                            self.handle(op);
                        }
                    }
                    return Ok(true);
                }
                WM_MOUSELEAVE => {
                    self.ui.hover = None;
                    self.dirty = true;
                    return Ok(true);
                }
                _ => (),
            }
        }
        if let Some(panel) = &self.panel {
            if panel.owns(h) && id == WM_MOUSEWHEEL {
                let d = ((m.wParam >> 16) as i16).signum() as i32;
                match self.ui.page {
                    Page::Chat => self.handle(Op::Scroll(4 * d)),
                    Page::Memory => self.handle(Op::NotePage(-d)),
                    _ => (),
                }
                return Ok(true);
            }
            if panel.owns(h) && id == WM_KEYDOWN && !shell::composing(h) {
                // Command keys on our own window only. Text is handled entirely
                // by the Edit control and is read only when submitted.
                match m.wParam as u16 {
                    VK_ESCAPE => {
                        self.close();
                        return Ok(true);
                    }
                    VK_TAB => {
                        let reverse = unsafe { GetKeyState(VK_SHIFT as i32) } < 0;
                        self.ui.focus = panel.tab(self.ui.focus, reverse);
                        self.dirty = true;
                        return Ok(true);
                    }
                    VK_RETURN | VK_SPACE if panel.focused().is_none() => {
                        if let Some(op) = self.ui.focus {
                            self.handle(op);
                        }
                        return Ok(true);
                    }
                    VK_RETURN => {
                        match panel.focused() {
                            Some(Entry::Chat) => self.handle(Op::Chat),
                            Some(Entry::Note) => self.handle(Op::SaveNote),
                            Some(Entry::Names) => self.handle(Op::Authorize),
                            Some(Entry::Key) => self.handle(Op::Connect),
                            Some(_) => {
                                self.ui.focus = panel.tab(None, false);
                            }
                            None => (),
                        }
                        return Ok(true);
                    }
                    VK_PRIOR | VK_NEXT if self.ui.page == Page::Chat => {
                        self.handle(Op::Scroll(if m.wParam == VK_PRIOR as usize {
                            12
                        } else {
                            -12
                        }));
                        return Ok(true);
                    }
                    _ => (),
                }
            }
        }
        Ok(false)
    }
    fn menu(&mut self) {
        self.collapse();
        self.speech = None;
        self.release(true);
        let pick = shell::menu(
            &self.windows,
            &self.data,
            self.ui.pass,
            self.ui.hidden,
            self.world.act() == Act::Sleep,
        );
        self.last_frame = Instant::now();
        if let Some(op) = pick {
            self.handle(op);
        }
    }
    fn pointer(&self, m: &MSG) -> [f32; 2] {
        // MSG.pt is already in desktop pixels at event time. Using the
        // window's newer position can make a walking pet drag itself.
        if self.verification.is_none() {
            return [m.pt.x as f32, m.pt.y as f32];
        }
        let [x, y] = point(m.lParam);
        let mut pos = POINT { x, y };
        unsafe {
            ClientToScreen(self.windows.pet, &mut pos);
        }
        [pos.x as f32, pos.y as f32]
    }
    fn press(&mut self, pt: [f32; 2]) {
        if self.ui.pass {
            return;
        }
        self.speech = None;
        self.drag = Some(Drag {
            origin: pt,
            offset: [pt[0] - self.world.x, pt[1] - self.world.y],
            last: pt,
            at: Instant::now(),
            held: false,
            velocity: [0.; 2],
        });
        if self.verification.is_none() {
            unsafe {
                SetCapture(self.windows.pet);
            }
        }
        let _ = self.schedule(15);
    }
    /// A non-activating window can lose move/up messages once the pointer
    /// crosses its transparent edge. Only during a press on this pet, check
    /// that same mouse button. There is no hook and no keyboard sampling.
    pub(super) fn finish_pointer_frame(&mut self) {
        if self.drag.is_none() || self.verification.is_some() {
            return;
        }
        if self.covered || self.ui.hidden || self.ui.pass {
            self.release(true);
            return;
        }
        let Some(pt) = desktop::cursor() else {
            self.release(true);
            return;
        };
        let pressed = unsafe {
            let primary = if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
                VK_RBUTTON
            } else {
                VK_LBUTTON
            };
            GetAsyncKeyState(primary as i32) < 0
        };
        self.continue_press(pt, pressed);
    }
    pub(super) fn continue_press(&mut self, pt: [f32; 2], pressed: bool) {
        if self.drag.as_ref().is_some_and(|d| d.last != pt) {
            self.move_pet(pt);
        }
        if !pressed {
            self.release(false);
        }
    }
    fn move_pet(&mut self, pt: [f32; 2]) {
        let Some(d) = &mut self.drag else {
            return;
        };
        if pt == d.last
            || (!d.held
                && (pt[0] - d.origin[0]).hypot(pt[1] - d.origin[1])
                    < 4. * self.monitor.dpi as f32 / 96.)
        {
            return;
        }
        d.held = true;
        self.quick = None;
        self.world.typing = false;
        let dt = d.at.elapsed().as_secs_f32().clamp(0.004, 0.14);
        for (axis, v) in d.velocity.iter_mut().enumerate() {
            let speed = (pt[axis] - d.last[axis]) / dt;
            *v += (speed.clamp(-2200., 2200.) - *v) * (1. - (-dt * 19.).exp());
        }
        d.at = Instant::now();
        d.last = pt;
        if pt[0] < self.monitor.whole.left
            || pt[0] >= self.monitor.whole.right
            || pt[1] < self.monitor.whole.top
            || pt[1] >= self.monitor.whole.bottom
        {
            self.monitor = desktop::monitor_at(pt);
            self.env.area = self.monitor.work;
            let new_scale = self.data.options.scale(self.monitor.dpi);
            for v in &mut d.offset {
                *v *= new_scale / self.env.scale;
            }
            self.env.scale = new_scale;
        }
        let pos = [pt[0] - d.offset[0], pt[1] - d.offset[1]];
        self.world.drag(self.env, pos, d.velocity);
        // Move immediately between animation frames, without rerasterizing.
        let (x, y) = (
            (self.world.x - art::FOOT_X * self.env.scale).round() as i32,
            (self.world.y - art::FOOT_Y * self.env.scale).round() as i32,
        );
        unsafe {
            SetWindowPos(
                self.windows.pet,
                null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
    fn release(&mut self, cancelled: bool) {
        let Some(d) = self.drag.take() else {
            return;
        };
        unsafe {
            if GetCapture() == self.windows.pet {
                ReleaseCapture();
            }
        }
        if d.held {
            if cancelled || d.at.elapsed().as_millis() > 78 {
                self.world.vx = 0.;
                self.world.vy = 0.;
            }
            self.world.release(self.env);
            if !cancelled {
                self.avoid_save = false;
            }
            if !cancelled
                && self.world.side() != 0.
                && !self.data.options.quiet
                && self.data.options.chatter
            {
                self.say("我挂在这里，给你腾点地方。");
            }
        } else if !cancelled {
            let act = self
                .world
                .tap_action(d.offset.map(|v| v / self.env.scale), self.frame);
            self.world.interact(&mut self.data.life, act);
            self.avoid_save = false;
            self.start_quick(Some(act));
        }
        self.reshow = true;
        self.dirty = true;
        let _ = self.schedule(16);
    }
}
