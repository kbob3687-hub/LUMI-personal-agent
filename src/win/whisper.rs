//! The idle companion never activates. Explicit short taps create a temporary
//! native text editor, distinct from the click-through speech layer.
use super::{
    desktop::instance,
    shell::{BUBBLE_CLASS, QUICK_CLASS},
    surface::{Font, Fonts, Label, Surface, colorref},
    wide,
};
use lumi::{
    bubbles::{self, Anchor, INPUT_H, INPUT_W, Placement},
    chat::Mode,
    ink::*,
};
use std::ptr::{null, null_mut};
use tiny_skia::Pixmap;
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{
        Controls::{EM_LIMITTEXT, EM_SETCUEBANNER},
        Input::KeyboardAndMouse::SetFocus,
        WindowsAndMessaging::*,
    },
};
use zeroize::Zeroizing;

struct Window(HWND);
impl Window {
    fn popup(class: &str, options: u32) -> Result<Self, &'static str> {
        let h = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW | options,
                wide(class).as_ptr(),
                wide("LUMI").as_ptr(),
                WS_POPUP | WS_CLIPCHILDREN,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                instance(),
                null(),
            )
        };
        if h.is_null() {
            Err("创建桌面小窗口失败。")
        } else {
            Ok(Self(h))
        }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        // Remove the borrowed DC before dropping the editor's surface or font.
        unsafe {
            SetWindowLongPtrW(self.0, GWLP_USERDATA, 0);
            DestroyWindow(self.0);
        }
    }
}
fn z(top: bool) -> HWND {
    if top { HWND_TOPMOST } else { HWND_NOTOPMOST }
}
fn pt(s: f32, v: f32) -> i32 {
    (s * v).round() as i32
}

pub struct Quick {
    window: Window,
    pub edit: HWND,
    // GDI controls borrow these until their parent is destroyed.
    _surface: Surface,
    _font: Font,
    scale: f32,
    pub pos: Placement,
    pub height: i32,
    width: i32,
    last_top: bool,
}
impl Quick {
    pub fn new(anchor: Anchor, mode: Mode, top: bool) -> Result<Self, &'static str> {
        let s = anchor.scale;
        let px = |v: f32| pt(s, v);
        let (width, height) = (px(INPUT_W), px(INPUT_H));
        let pos = anchor.place(width, height);
        let mut surface = Surface::new(width, height)?;
        let mut buffer = Pixmap::new(width as u32, height as u32).ok_or("快速输入尺寸异常。")?;
        buffer.fill(color(0xffffff));
        let mut c = Canvas::new(&mut buffer, s);
        let (name, tint, ink, hint) = match mode {
            Mode::Offline => ("离线", 0xe2f5ef, 0x166959, "和 LUMI 说句话…"),
            Mode::Local => ("本机", 0xece9ff, 0x584f9b, "发给本机模型…"),
            Mode::Cloud => ("云端", 0xffebde, 0x9a482a, "发送前会确认…"),
        };
        c.stroke(
            &round(1., 1., INPUT_W - 2., INPUT_H - 2., 19.),
            0xbcb9d9,
            2.,
        );
        c.fill(&round(9., 9., 42., 28., 13.), tint);
        c.dot(
            229.,
            23.,
            16.,
            linear(229., 7., 229., 39., [0x736fc5, 0x534d9a]),
        );
        c.stroke(&path(229., 30.).l(229., 16.).end(), 0xffffff, 2.1);
        c.stroke(
            &path(222., 23.).l(229., 16.).l(236., 23.).end(),
            0xffffff,
            2.1,
        );
        for d in [-1., 1.] {
            c.stroke(
                &path(257., 23. - 5. * d).l(267., 23. + 5. * d).end(),
                0x737394,
                1.8,
            );
        }
        surface.copy(&buffer);
        Fonts::default().paint(
            surface.dc,
            s,
            &[Label {
                text: name.into(),
                box_: [9., 8., 42., 29.],
                px: 12.,
                color: ink,
                bold: true,
                flags: DT_SINGLELINE | DT_CENTER | DT_VCENTER,
            }],
        );
        let font = Font::new(px(14.), false, false);
        let window = Window::popup(QUICK_CLASS, if top { WS_EX_TOPMOST } else { 0 })?;
        let h = window.0;
        // SAFETY: all windows are created on the GUI thread. Windows owns
        // the successful region and the child control. We own their parent.
        let edit = unsafe {
            let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, px(40.), px(40.));
            if region.is_null() || SetWindowRgn(h, region, 0) == 0 {
                if !region.is_null() {
                    DeleteObject(region);
                }
                return Err("不能设置快速输入的边框。");
            }
            SetWindowLongPtrW(h, GWLP_USERDATA, surface.dc as isize);
            let edit = CreateWindowExW(
                0,
                wide("EDIT").as_ptr(),
                null(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL as u32,
                px(58.),
                px(13.),
                px(150.),
                px(23.),
                h,
                null_mut(),
                instance(),
                null(),
            );
            if edit.is_null() {
                return Err("无法打开迷你输入框。");
            }
            if !super::shell::watch_ime(edit) {
                return Err("未能初始化输入法支持。");
            }
            SendMessageW(edit, WM_SETFONT, font.0 as usize, 1);
            SendMessageW(edit, EM_LIMITTEXT, 600, 0);
            SendMessageW(edit, EM_SETCUEBANNER, 1, wide(hint).as_ptr() as isize);
            // Unit-test film exports should never move the user's focus.
            let flags = if cfg!(test) {
                SWP_NOACTIVATE
            } else {
                SWP_SHOWWINDOW
            };
            SetWindowPos(h, z(top), pos.left, pos.top, width, height, flags);
            if !cfg!(test) {
                SetForegroundWindow(h);
                SetFocus(edit);
            }
            UpdateWindow(h);
            edit
        };
        Ok(Self {
            window,
            edit,
            _surface: surface,
            _font: font,
            scale: s,
            pos,
            height,
            width,
            last_top: top,
        })
    }
    pub fn hwnd(&self) -> HWND {
        self.window.0
    }
    pub fn focus(&self) {
        unsafe {
            SetFocus(self.edit);
        }
    }
    /// Write a synthetic prompt into this verification instance only.
    pub fn stage(&self, text: &str, file: &std::path::Path) -> Result<(), &'static str> {
        let out = Surface::new(self.width, self.height)?;
        unsafe {
            SendMessageW(self.edit, WM_SETTEXT, 0, wide(text).as_ptr() as isize);
            BitBlt(
                out.dc,
                0,
                0,
                self.width,
                self.height,
                self._surface.dc,
                0,
                0,
                SRCCOPY,
            );
            let old = SaveDC(out.dc);
            SetViewportOrgEx(out.dc, pt(self.scale, 58.), pt(self.scale, 13.), null_mut());
            SendMessageW(
                self.edit,
                WM_PRINTCLIENT,
                out.dc as usize,
                PRF_CLIENT as isize,
            );
            RestoreDC(out.dc, old);
        }
        if self.read().as_str() != text {
            return Err("快速输入测试文本异常。");
        }
        out.png(file, true).map_err(|_| "导出快速输入框失败。")
    }
    pub fn read(&self) -> Zeroizing<String> {
        let mut buf = Zeroizing::new([0u16; 601]);
        let n =
            unsafe { SendMessageW(self.edit, WM_GETTEXT, buf.len(), buf.as_mut_ptr() as isize) };
        Zeroizing::new(String::from_utf16_lossy(&buf[..n.clamp(0, 600) as usize]))
    }
    pub fn x(&self, physical: i32) -> f32 {
        physical as f32 / self.scale
    }
    pub fn place(&mut self, anchor: Anchor, top: bool) {
        let pos = anchor.place(self.width, self.height);
        if (pos.left, pos.top, top) != (self.pos.left, self.pos.top, self.last_top) {
            unsafe {
                SetWindowPos(
                    self.hwnd(),
                    z(top),
                    pos.left,
                    pos.top,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOSIZE,
                );
            }
            self.pos = pos;
            self.last_top = top;
        }
    }
}
impl Drop for Quick {
    fn drop(&mut self) {
        unsafe {
            SendMessageW(self.edit, WM_SETTEXT, 0, wide("").as_ptr() as isize);
        }
    }
}

pub struct Speech {
    window: Window,
    body: Surface,
    lines: Vec<String>,
    scale: f32,
    tip: i32,
    above: bool,
    start: f64,
    end: f64,
    last: Option<(i32, i32, u8)>,
    last_top: bool,
}
impl Speech {
    pub fn new(text: &str, anchor: Anchor, now: f64, top: bool) -> Result<Self, &'static str> {
        let lines = bubbles::excerpt(text);
        let scale = anchor.scale;
        let font = Font::new(pt(scale, 14.), false, false);
        let measured = Surface::new(1, 1)?;
        let mut longest = 0;
        unsafe {
            let old = SelectObject(measured.dc, font.0);
            for line in &lines {
                let text = wide(line);
                let mut size: SIZE = std::mem::zeroed();
                GetTextExtentPoint32W(
                    measured.dc,
                    text.as_ptr(),
                    (text.len() - 1) as i32,
                    &mut size,
                );
                longest = longest.max(size.cx);
            }
            SelectObject(measured.dc, old);
        }
        let width = (longest + pt(scale, 51.)).clamp(pt(scale, 104.), pt(scale, INPUT_W));
        let height = pt(scale, 33. + lines.len() as f32 * 21.);
        let body = Surface::new(width, height)?;
        let window = Window::popup(
            BUBBLE_CLASS,
            WS_EX_LAYERED
                | WS_EX_TRANSPARENT
                | WS_EX_NOACTIVATE
                | if top { WS_EX_TOPMOST } else { 0 },
        )?;
        let mut speech = Self {
            window,
            body,
            lines,
            scale,
            tip: -100,
            above: true,
            start: now,
            end: now + bubbles::duration(text),
            last: None,
            last_top: top,
        };
        speech.place(anchor, now, top, false);
        Ok(speech)
    }
    pub fn hwnd(&self) -> HWND {
        self.window.0
    }
    fn paint(&mut self, position: Placement) {
        let s = self.scale;
        let width = self.body.width as f32 / s;
        let height = self.body.height as f32 / s;
        self.tip = position.tip;
        self.above = position.above;
        let tip = self.tip as f32 / s;
        let mut img = Pixmap::new(self.body.width as u32, self.body.height as u32).unwrap();
        let mut c = Canvas::new(&mut img, s);
        let y = if self.above { 3. } else { 12. };
        let h = height - 17.;
        let b = y + h;
        let edge = 0xbab4d2;
        let tail = |v: f32| {
            let d = if self.above { 1. } else { -1. };
            let root = if self.above { b } else { y };
            let side = if tip < width / 2. { -1. } else { 1. };
            path(tip - 8., root + v)
                .q(
                    tip - 4.,
                    root + 3. * d + v,
                    tip + side * 1.8,
                    root + 7.8 * d + v,
                )
                .q(tip + 2. * side, root + 9.2 * d + v, tip + 8., root + v)
                .end()
        };
        c.fill(
            &round(3., y + 2.5, width - 6., h, 15.),
            alpha(0x312345, 0.16),
        );
        c.fill(&tail(2.), alpha(0x312345, 0.14));
        c.art(&round(3., y, width - 6., h, 15.), 0xfffefa, edge, 1.1);
        c.fill(&tail(0.), 0xfffefa);
        let root = if self.above { b } else { y };
        c.fill(&round(tip - 7.4, root - 1.15, 14.8, 2.3, 0.), 0xfffefa);
        c.stroke(&tail(0.), edge, 1.1);
        let ay = y + 17.4;
        c.haze(18., ay, 10., 10., 0xffc475, 0.35);
        c.art(&star(18., ay, 5.1, 7.1), 0xffcd64, 0xc48448, 0.95);
        c.dot(24., ay - 5.1, 1.35, 0xe9ac60);
        self.body.copy(&img);
        let font = Font::new(pt(s, 14.), false, false);
        // The text is always inside an opaque bed. Limit DrawTextW to each
        // line so a long URL or a fallback font cannot escape its balloon.
        let dc = self.body.dc;
        unsafe {
            let old = SelectObject(dc, font.0);
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, colorref(0x302c4b));
            for (i, part) in self.lines.iter().enumerate() {
                let top = y + 7. + i as f32 * 21.;
                let mut r = RECT {
                    left: pt(s, 30.),
                    top: pt(s, top),
                    right: pt(s, width - 16.),
                    bottom: pt(s, top + 21.),
                };
                let text = wide(part);
                DrawTextW(
                    dc,
                    text.as_ptr(),
                    (text.len() - 1) as i32,
                    &mut r,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                );
                self.body.seal_text(r);
            }
            SelectObject(dc, old);
        }
        self.last = None;
    }
    pub fn animating(&self, now: f64) -> bool {
        now - self.start < 0.18 || self.end - now < 0.28
    }
    pub fn place(&mut self, anchor: Anchor, now: f64, top: bool, reduced: bool) -> bool {
        if now >= self.end || (self.scale - anchor.scale).abs() > 0.01 {
            return false;
        }
        let p = anchor.place(self.body.width, self.body.height);
        if p.above != self.above || (p.tip - self.tip).abs() > 2 {
            self.paint(p);
        }
        let visibility = if reduced {
            1.
        } else {
            ((now - self.start) / 0.16)
                .min((self.end - now) / 0.25)
                .clamp(0.085, 1.)
        };
        let a = (visibility * (2. - visibility) * 255.).round() as u8;
        let y = p.top + ((1. - visibility) * 4. * self.scale as f64).round() as i32;
        let target = (p.left, y, a);
        if self.last != Some(target) && !self.body.layer_alpha(self.hwnd(), p.left, y, a) {
            return false;
        }
        if self.last.is_none() || self.last_top != top {
            unsafe {
                SetWindowPos(
                    self.hwnd(),
                    z(top),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE
                        | SWP_NOSIZE
                        | SWP_NOACTIVATE
                        | if cfg!(test) { 0 } else { SWP_SHOWWINDOW },
                );
            }
        }
        self.last_top = top;
        self.last = Some(target);
        true
    }
    #[cfg(test)]
    pub fn placement(&self) -> Option<(i32, i32, u8)> {
        self.last
    }
    pub fn snapshot(&self, path: &std::path::Path) -> Result<(), String> {
        self.body.png(path, false)
    }
}
impl Drop for Speech {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.lines.zeroize();
    }
}
