use super::*;
use crate::win::{
    desktop::{Monitor, instance},
    shell::PANEL_STYLE,
    surface::Font,
    wide,
};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::*,
    UI::{
        Controls::{EM_GETCUEBANNER, EM_LIMITTEXT, EM_SETCUEBANNER},
        HiDpi::*,
        Input::KeyboardAndMouse::{GetFocus, SetFocus},
        WindowsAndMessaging::*,
    },
};
use zeroize::{Zeroize, Zeroizing};

struct Edit {
    h: HWND,
    id: Entry,
}
impl Edit {
    fn create(parent: HWND, scale: f32, field: &Field, font: &Font) -> Result<Self, &'static str> {
        let [x, y, w, h] = field.area.map(|v| (v * scale).round() as i32);
        let style = WS_CHILD
            | WS_VISIBLE
            | WS_TABSTOP
            | ES_AUTOHSCROLL as u32
            | if field.id == Entry::Key {
                ES_PASSWORD as u32
            } else {
                0
            };
        let title = wide(&field.value);
        // SAFETY: these controls are created and owned by this panel only.
        unsafe {
            let control = CreateWindowExW(
                0,
                wide("EDIT").as_ptr(),
                title.as_ptr(),
                style,
                x,
                y,
                w,
                h,
                parent,
                null_mut(),
                instance(),
                null(),
            );
            if control.is_null() {
                return Err("无法创建输入框，请重新打开小屋。");
            }
            if !crate::win::shell::watch_ime(control) {
                DestroyWindow(control);
                return Err("未能初始化输入法支持。");
            }
            SendMessageW(control, WM_SETFONT, font.0 as usize, 1);
            SendMessageW(control, EM_LIMITTEXT, field.limit, 0);
            SendMessageW(
                control,
                EM_SETCUEBANNER,
                1,
                wide(field.hint).as_ptr() as isize,
            );
            Ok(Self {
                h: control,
                id: field.id,
            })
        }
    }
    fn read(&self) -> Zeroizing<String> {
        // No generic HWND input. Only read our own Edit on explicit submit.
        let mut buf = Zeroizing::new(vec![0u16; 2049]);
        let size =
            unsafe { SendMessageW(self.h, WM_GETTEXT, buf.len(), buf.as_mut_ptr() as isize) };
        Zeroizing::new(String::from_utf16_lossy(
            &buf[..size.clamp(0, 2048) as usize],
        ))
    }
    fn clear(&self) {
        unsafe {
            SendMessageW(self.h, WM_SETTEXT, 0, wide("").as_ptr() as isize);
        }
    }
}
impl Drop for Edit {
    fn drop(&mut self) {
        self.clear();
        unsafe {
            DestroyWindow(self.h);
        }
    }
}

pub struct Panel {
    h: HWND,
    scale: f32,
    surface: Surface,
    fonts: Fonts,
    layout: Layout,
    portrait: Option<Portrait>,
    edits: Vec<Edit>,
    input_font: Font,
    pub visible: bool,
    offscreen: bool,
    dpi: u32,
}
impl Panel {
    pub fn new(h: HWND, m: Monitor) -> Result<Self, &'static str> {
        let scale = (m.dpi as f32 / 96.)
            .min((m.work.width() - 34.) / WIDTH)
            .min((m.work.height() - 73. * m.dpi as f32 / 96.) / HEIGHT)
            .clamp(0.55, 3.);
        let w = (WIDTH * scale).round() as i32;
        let hgt = (HEIGHT * scale).round() as i32;
        let surface = Surface::new(w, hgt)?;
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: hgt,
        };
        unsafe {
            AdjustWindowRectExForDpi(&mut rect, PANEL_STYLE, 0, WS_EX_APPWINDOW, m.dpi);
            let ww = rect.right - rect.left;
            let wh = rect.bottom - rect.top;
            let left = (m.work.left + (m.work.width() - ww as f32) * 0.5).round() as i32;
            let top = (m.work.top + (m.work.height() - wh as f32) * 0.5).round() as i32;
            SetWindowPos(
                h,
                null_mut(),
                left,
                top,
                ww,
                wh,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        Ok(Self {
            h,
            scale,
            surface,
            fonts: Fonts::default(),
            layout: Layout::default(),
            portrait: None,
            edits: vec![],
            input_font: Font::new((15. * scale).round() as i32, false, false),
            visible: false,
            offscreen: false,
            dpi: m.dpi,
        })
    }
    pub fn offscreen(h: HWND, m: Monitor) -> Result<Self, &'static str> {
        let mut p = Self::new(h, m)?;
        p.offscreen = true;
        Ok(p)
    }
    pub fn present(&mut self, v: &View<'_>) -> Result<(), &'static str> {
        let layout = compose(
            &mut self.surface,
            &mut self.fonts,
            self.scale,
            v,
            &mut self.portrait,
        );
        let changed = layout.fields.len() != self.edits.len()
            || layout
                .fields
                .iter()
                .zip(&self.edits)
                .any(|(a, b)| a.id != b.id);
        if changed {
            self.edits.clear();
            for field in &layout.fields {
                self.edits
                    .push(Edit::create(self.h, self.scale, field, &self.input_font)?);
            }
        }
        self.layout = layout;
        if self.offscreen {
            return Ok(());
        }
        unsafe {
            SetWindowLongPtrW(self.h, GWLP_USERDATA, self.surface.dc as isize);
            InvalidateRect(self.h, null(), 0);
            if !self.visible {
                ShowWindow(self.h, SW_RESTORE);
                SetForegroundWindow(self.h);
                self.visible = true;
            }
            UpdateWindow(self.h);
            if changed {
                self.focus_edit();
            }
        }
        Ok(())
    }
    pub fn animate(&mut self, pose: Pose) -> bool {
        if self.offscreen || !self.visible {
            return false;
        }
        let Some(p) = self.portrait.as_mut() else {
            return false;
        };
        p.paint(&mut self.surface, pose);
        let rect = RECT {
            left: p.left,
            top: 0,
            right: p.left + p.frame.width() as i32,
            bottom: p.frame.height() as i32,
        };
        unsafe {
            InvalidateRect(self.h, &rect, 0);
        }
        true
    }
    pub fn bring_forward(&self) {
        unsafe {
            ShowWindow(self.h, SW_RESTORE);
            SetForegroundWindow(self.h);
        }
    }
    pub fn focus_edit(&self) {
        if let Some(edit) = self.edits.first() {
            unsafe {
                SetFocus(edit.h);
            }
        }
    }
    pub fn focused(&self) -> Option<Entry> {
        let h = unsafe { GetFocus() };
        self.edits.iter().find(|e| e.h == h).map(|e| e.id)
    }
    pub fn owns(&self, window: HWND) -> bool {
        self.h == window || self.edits.iter().any(|e| e.h == window)
    }
    pub fn tab(&self, focus: Option<Op>, reverse: bool) -> Option<Op> {
        let n = self.edits.len() + self.layout.buttons.len();
        if n == 0 {
            return None;
        }
        let current = if let Some(id) = self.focused() {
            self.edits.iter().position(|e| e.id == id)
        } else {
            self.layout
                .buttons
                .iter()
                .position(|b| Some(b.op) == focus)
                .map(|i| i + self.edits.len())
        };
        let next = if reverse {
            (current.unwrap_or(0) + n - 1) % n
        } else {
            (current.unwrap_or(n - 1) + 1) % n
        };
        if next < self.edits.len() {
            unsafe {
                SetFocus(self.edits[next].h);
            }
            None
        } else {
            unsafe {
                SetFocus(self.h);
            }
            Some(self.layout.buttons[next - self.edits.len()].op)
        }
    }
    pub fn value(&self, id: Entry) -> Zeroizing<String> {
        self.edits
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.read())
            .unwrap_or_default()
    }
    pub fn clear(&self, id: Entry) {
        if let Some(e) = self.edits.iter().find(|e| e.id == id) {
            e.clear();
        }
    }
    pub fn reset_inputs(&mut self) {
        self.edits.clear();
    }
    pub fn dpi(&self) -> u32 {
        self.dpi
    }
    pub fn stage_note(&self, text: &str) {
        if let Some(edit) = self.edits.iter().find(|e| e.id == Entry::Note) {
            unsafe {
                SendMessageW(edit.h, WM_SETTEXT, 0, wide(text).as_ptr() as isize);
            }
        }
    }
    pub fn has_cue(&self, id: Entry) -> bool {
        let Some(edit) = self.edits.iter().find(|e| e.id == id) else {
            return false;
        };
        let mut hint = [0u16; 256];
        // Query only our own authored placeholder, never the edit's contents.
        let ok = unsafe {
            SendMessageW(
                edit.h,
                EM_GETCUEBANNER,
                hint.as_mut_ptr() as usize,
                hint.len() as isize,
            )
        };
        ok != 0 && hint[0] != 0
    }
    pub fn stage_click(&self, op: Op) -> bool {
        let Some(b) = self.layout.buttons.iter().find(|b| b.op == op) else {
            return false;
        };
        let [x, y, w, h] = b.area;
        let px = ((x + w * 0.5) * self.scale).round() as isize;
        let py = ((y + h * 0.5) * self.scale).round() as isize;
        let pos = px | (py << 16);
        unsafe {
            PostMessageW(self.h, WM_LBUTTONDOWN, 1, pos);
            PostMessageW(self.h, WM_LBUTTONUP, 0, pos);
        }
        true
    }
    pub fn hit(&self, x: i32, y: i32) -> Option<Op> {
        self.layout
            .buttons
            .iter()
            .rev()
            .find(|b| b.contains(x as f32 / self.scale, y as f32 / self.scale))
            .map(|b| b.op)
    }
    pub fn save(&self, path: &std::path::Path) -> Result<(), String> {
        self.surface.png(path, true)
    }
}
impl Drop for Panel {
    fn drop(&mut self) {
        // Disassociate the cached DC before Rust destroys its surface.
        unsafe {
            SetWindowLongPtrW(self.h, GWLP_USERDATA, 0);
            ShowWindow(self.h, SW_HIDE);
        }
        self.edits.clear();
        for label in &mut self.layout.labels {
            label.text.zeroize();
        }
    }
}
