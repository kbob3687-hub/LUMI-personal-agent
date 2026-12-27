//! Daily interactions stay on the desktop. Nothing in this file queries
//! another app's text or synthesizes system-wide input.
use super::*;

impl App {
    fn anchor(&self) -> Anchor {
        let scale = Anchor::scale_for(self.env.area, self.monitor.dpi);
        Anchor {
            work: self.env.area,
            scale,
            x: self.world.x,
            top: self.world.y - 313. * self.env.scale - 3. * scale,
            feet: self.world.y,
        }
    }
    fn speech_anchor(&self) -> Anchor {
        let mut a = self.anchor();
        if let Some(q) = &self.quick {
            if q.pos.above {
                a.top = q.pos.top as f32 - 2. * a.scale;
            } else {
                a.feet = (q.pos.top + q.height) as f32;
            }
        } else {
            a.top += self.frame.lie * 106. * self.env.scale;
        }
        a
    }
    pub(super) fn say(&mut self, text: &str) {
        if self.covered || self.ui.hidden || self.is_soak() {
            return;
        }
        let now = self.now();
        self.speech = Speech::new(text, self.speech_anchor(), now, self.data.options.topmost).ok();
        self.voice.later(now);
        let _ = self.schedule(20);
    }
    pub(super) fn collapse(&mut self) {
        self.quick = None;
        self.world.typing = false;
        self.next_env = 0.;
    }
    pub(super) fn start_quick(&mut self, tapped: Option<Act>) {
        if self.is_soak() {
            return;
        }
        if self.covered || self.ui.hidden {
            self.restore();
            if self.covered {
                return;
            }
        }
        if self.panel.is_some() {
            self.close();
        }
        if self.pending.is_some() {
            self.say("还在等上一条回复。");
            return;
        }
        if let Some(q) = &self.quick {
            q.focus();
            return;
        }
        if tapped.is_none() && self.world.act().moving() {
            self.world.interact(&mut self.data.life, Act::Listen);
        }
        match Quick::new(self.anchor(), self.ui.mode, self.data.options.topmost) {
            Err(_) => self.say("暂时打不开输入框，右键可以查看对话。"),
            Ok(q) => {
                self.quick = Some(q);
                self.world.typing = true;
                self.next_env = 0.;
                if !self.data.options.quiet && self.data.options.chatter {
                    self.say(bubbles::tap_line(tapped.unwrap_or(Act::Pet)));
                }
            }
        }
    }
    fn submit_quick(&mut self) {
        let Some(q) = &self.quick else {
            return;
        };
        let text = q.read();
        self.send_chat(&text, true);
        self.reshow = true;
        let _ = self.schedule(16);
    }
    pub(super) fn quick_event(&mut self, m: &MSG) -> bool {
        let Some(q) = &self.quick else {
            return false;
        };
        if m.hwnd == q.hwnd() {
            match m.message {
                shell::BLUR if unsafe { GetActiveWindow() } == q.hwnd() => return true,
                shell::HIDE_PANEL | shell::BLUR | shell::REFRESH => {
                    self.collapse();
                    self.speech = None;
                }
                shell::REORDER => (),
                WM_LBUTTONUP => {
                    let x = q.x(m.lParam as i16 as i32);
                    if x >= 248. {
                        self.collapse();
                        self.speech = None;
                    } else if x >= 210. {
                        self.submit_quick();
                    } else {
                        q.focus();
                    }
                }
                WM_LBUTTONDOWN => (),
                _ => return false,
            }
            return true;
        }
        if m.hwnd == q.edit && m.message == WM_KEYDOWN && !shell::composing(q.edit) {
            match m.wParam as u16 {
                VK_ESCAPE => {
                    self.collapse();
                    self.speech = None;
                }
                VK_RETURN => self.submit_quick(),
                _ => return false,
            }
            return true;
        }
        false
    }
    pub(super) fn nearby_tick(&mut self, now: f64, visible: bool, arrived: bool) {
        if self.is_soak() {
            return;
        }
        let top = self.data.options.topmost;
        if !visible {
            if self.quick.is_some() {
                self.collapse();
            }
            self.speech = None;
        }
        let anchor = self.anchor();
        if let Some(q) = &mut self.quick {
            q.place(anchor, top);
        }
        let anchor = self.speech_anchor();
        if let Some(s) = &mut self.speech
            && !s.place(anchor, now, top, self.env.reduced)
        {
            self.speech = None;
        }
        let enabled = visible
            && self.panel.is_none()
            && self.quick.is_none()
            && !self.ui.pass
            && self.data.options.chatter
            && self.speech.is_none()
            && self.pending.is_none()
            && self.drag.is_none()
            && !self.world.pinned_sleep();
        if let Some(note) = self
            .voice
            .consider(now, self.world.act(), self.env, enabled, arrived)
        {
            self.say(note);
        }
    }
}
