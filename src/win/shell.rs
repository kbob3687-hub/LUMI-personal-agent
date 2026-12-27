use super::{desktop::instance, wide};
use std::{
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{Shell::*, WindowsAndMessaging::*},
};

pub const TRAY: u32 = WM_APP + 18;
pub const HIDE_PANEL: u32 = WM_APP + 19;
pub const RESUME: u32 = WM_APP + 20;
pub const REFRESH: u32 = WM_APP + 21;
pub const QUIT: u32 = WM_APP + 22;
pub const WAKE_PANEL: u32 = WM_APP + 23;
pub const LOST_CAPTURE: u32 = WM_APP + 24;
pub const TRAY_RELAY: u32 = WM_APP + 25;
pub const REORDER: u32 = WM_APP + 26;
pub const RELOAD_TRAY: u32 = WM_APP + 27;
pub const BLUR: u32 = WM_APP + 28;
pub const QUICK_CLASS: &str = "LUMI.Quick.v1";
pub const BUBBLE_CLASS: &str = "LUMI.Speech.v1";
static TASKBAR_CREATED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub const PET_CLASS: &str = "LUMI.Desktop.Companion.v1";
const BOOK_CLASS: &str = "LUMI.Notebook.v1";

/// Track one bit on each of our own EDIT controls. Never read an IME
/// composition, candidate list or keystroke. During composition the control
/// and IME own Return, Tab, Space and Escape, not the application.
unsafe extern "system" fn ime_proc(
    h: HWND,
    m: u32,
    w: WPARAM,
    l: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    unsafe {
        match m {
            WM_IME_STARTCOMPOSITION | WM_IME_ENDCOMPOSITION | WM_KILLFOCUS => {
                SetWindowSubclass(
                    h,
                    Some(ime_proc),
                    id,
                    usize::from(m == WM_IME_STARTCOMPOSITION),
                );
            }
            WM_NCDESTROY => {
                RemoveWindowSubclass(h, Some(ime_proc), id);
            }
            _ => (),
        }
        DefSubclassProc(h, m, w, l)
    }
}
pub fn watch_ime(edit: HWND) -> bool {
    unsafe { SetWindowSubclass(edit, Some(ime_proc), 1, 0) != 0 }
}
pub fn composing(edit: HWND) -> bool {
    let mut state = 0;
    unsafe { GetWindowSubclass(edit, Some(ime_proc), 1, &mut state) != 0 && state != 0 }
}

/// Held for the whole user session, including profile load and final flush.
/// Two launches in the same instant cannot race on the encrypted save.
pub struct Instance(HANDLE);
impl Instance {
    pub fn acquire() -> Result<Option<Self>, &'static str> {
        use windows_sys::Win32::System::Threading::CreateMutexW;
        let name = wide(r"Local\LUMI.Companion.Desktop.SingleInstance.v1");
        unsafe {
            SetLastError(0);
            let handle = CreateMutexW(null(), 0, name.as_ptr());
            let last = GetLastError();
            if handle.is_null() {
                return Err("无法建立本地单实例保护。");
            }
            let guard = Self(handle);
            if last == ERROR_ALREADY_EXISTS {
                return Ok(None);
            }
            Ok(Some(guard))
        }
    }
}
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

pub fn error(owner: HWND, message: &str) {
    unsafe {
        MessageBoxW(
            owner,
            wide(message).as_ptr(),
            wide("LUMI").as_ptr(),
            MB_OK | MB_ICONWARNING,
        );
    }
}
pub fn ask(owner: HWND, title: &str, message: &str) -> bool {
    unsafe {
        MessageBoxW(
            owner,
            wide(message).as_ptr(),
            wide(title).as_ptr(),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        ) == IDYES
    }
}
/// Callbacks never borrow the application. Even in a modal loop no callback
/// can re-enter Rust with a second mutable reference to its state.
unsafe extern "system" fn pet_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_ERASEBKGND => 1,
            WM_MOUSEACTIVATE => MA_NOACTIVATE as isize,
            // Sent notifications bypass GetMessage. Relay them onto the
            // application queue without borrowing App across a callback.
            TRAY => {
                PostMessageW(h, TRAY_RELAY, w, l);
                0
            }
            event
                if event != 0
                    && event == TASKBAR_CREATED.load(std::sync::atomic::Ordering::Relaxed) =>
            {
                PostMessageW(h, RELOAD_TRAY, w, l);
                0
            }
            WM_CLOSE => {
                PostMessageW(h, QUIT, 0, 0);
                0
            }
            WM_CAPTURECHANGED => {
                PostMessageW(h, LOST_CAPTURE, 0, 0);
                0
            }
            WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_DPICHANGED => {
                PostMessageW(h, REFRESH, 0, 0);
                0
            }
            WM_POWERBROADCAST => {
                PostMessageW(h, RESUME, 0, 0);
                1
            }
            WM_ENDSESSION if w != 0 => {
                PostMessageW(h, QUIT, 0, 0);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}
unsafe extern "system" fn quick_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if m == WM_ACTIVATE && (w as u16) == WA_INACTIVE as u16 {
            PostMessageW(h, BLUR, 0, 0);
        }
        book_proc(h, m, w, l)
    }
}
unsafe extern "system" fn speech_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_NCHITTEST => HTTRANSPARENT as isize,
        WM_MOUSEACTIVATE => MA_NOACTIVATE as isize,
        WM_ERASEBKGND => 1,
        _ => unsafe { DefWindowProcW(h, m, w, l) },
    }
}
unsafe extern "system" fn book_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_ERASEBKGND => 1,
            WM_CLOSE => {
                PostMessageW(h, HIDE_PANEL, 0, 0);
                0
            }
            WM_DPICHANGED | WM_DISPLAYCHANGE => {
                PostMessageW(h, REFRESH, 0, 0);
                0
            }
            WM_ACTIVATE => {
                PostMessageW(h, REORDER, 0, 0);
                DefWindowProcW(h, m, w, l)
            }
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                let dc = BeginPaint(h, &mut ps);
                // This slot holds an HDC, not a pointer to a Rust object.
                let source = GetWindowLongPtrW(h, GWLP_USERDATA) as HDC;
                if !source.is_null() {
                    let r = ps.rcPaint;
                    BitBlt(
                        dc,
                        r.left,
                        r.top,
                        r.right - r.left,
                        r.bottom - r.top,
                        source,
                        r.left,
                        r.top,
                        SRCCOPY,
                    );
                }
                EndPaint(h, &ps);
                0
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
                SetTextColor(w as HDC, super::surface::colorref(0x242642));
                SetBkColor(w as HDC, 0xffffff);
                GetStockObject(WHITE_BRUSH) as LRESULT
            }
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}

pub struct Windows {
    pub pet: HWND,
    pub panel: HWND,
    pub icon: HICON,
    pub restart: u32,
    pub tray_ok: bool,
}
impl Windows {
    pub fn existing() -> bool {
        // No title is passed or read. Only our registered class is looked up.
        unsafe {
            let h = FindWindowW(wide(PET_CLASS).as_ptr(), null());
            if h.is_null() {
                return false;
            }
            PostMessageW(h, WAKE_PANEL, 0, 0);
            true
        }
    }
    pub fn create(check: bool) -> Result<Self, &'static str> {
        unsafe {
            let pet_class = if check {
                "LUMI.Desktop.Check.v1"
            } else {
                PET_CLASS
            };
            let inst = instance();
            let mut icon = LoadIconW(inst, 1usize as _);
            if icon.is_null() {
                icon = LoadIconW(null_mut(), IDI_APPLICATION);
            }
            for (name, callback, style, cursor) in [
                (pet_class, pet_proc as WndProcFn, CS_DBLCLKS, IDC_HAND),
                (BOOK_CLASS, book_proc as WndProcFn, 0, IDC_ARROW),
                (QUICK_CLASS, quick_proc as WndProcFn, 0, IDC_HAND),
                (BUBBLE_CLASS, speech_proc as WndProcFn, 0, IDC_ARROW),
            ] {
                let class = wide(name);
                let mut wc: WNDCLASSEXW = zeroed();
                wc.cbSize = size_of::<WNDCLASSEXW>() as u32;
                wc.hInstance = inst;
                wc.hCursor = LoadCursorW(null_mut(), cursor);
                wc.hIcon = icon;
                wc.hIconSm = icon;
                wc.lpszClassName = class.as_ptr();
                wc.lpfnWndProc = Some(callback);
                wc.style = style;
                if RegisterClassExW(&wc) == 0 {
                    return Err("无法注册 LUMI 窗口。");
                }
            }
            let pet = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
                wide(pet_class).as_ptr(),
                wide("LUMI").as_ptr(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                inst,
                null(),
            );
            if pet.is_null() {
                return Err("无法创建透明桌面窗口。");
            }
            let panel = CreateWindowExW(
                WS_EX_APPWINDOW,
                wide(BOOK_CLASS).as_ptr(),
                wide("LUMI  ·  星光小屋").as_ptr(),
                PANEL_STYLE,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                848,
                596,
                null_mut(),
                null_mut(),
                inst,
                null(),
            );
            if panel.is_null() {
                DestroyWindow(pet);
                return Err("无法创建 LUMI 小屋。");
            }
            let restart = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
            TASKBAR_CREATED.store(restart, std::sync::atomic::Ordering::Relaxed);
            Ok(Self {
                pet,
                panel,
                icon,
                restart,
                tray_ok: false,
            })
        }
    }
    pub fn tray(&mut self, add: bool) {
        let mut ni: NOTIFYICONDATAW = unsafe { zeroed() };
        ni.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        ni.hWnd = self.pet;
        ni.uID = 1;
        ni.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
        ni.uCallbackMessage = TRAY;
        ni.hIcon = self.icon;
        let tip = wide("LUMI  ·  点击打开小屋，右键查看操作");
        ni.szTip[..tip.len()].copy_from_slice(&tip);
        self.tray_ok =
            unsafe { Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &ni) != 0 } && add;
    }
    pub fn passthrough(&self, pass: bool) {
        unsafe {
            let old = GetWindowLongPtrW(self.pet, GWL_EXSTYLE) as u32;
            let new = if pass {
                old | WS_EX_TRANSPARENT
            } else {
                old & !WS_EX_TRANSPARENT
            };
            SetWindowLongPtrW(self.pet, GWL_EXSTYLE, new as isize);
        }
    }
    pub fn behind_panel(&self) {
        // Keep the book's controls clickable on small screens. Neither
        // window should become the foreground window because of reordering.
        self.float(false);
        unsafe {
            SetWindowPos(
                self.pet,
                self.panel,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
        }
    }
    pub fn float(&self, top: bool) {
        unsafe {
            SetWindowPos(
                self.pet,
                if top { HWND_TOPMOST } else { HWND_NOTOPMOST },
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}
type WndProcFn = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
pub const PANEL_STYLE: u32 =
    WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
impl Drop for Windows {
    fn drop(&mut self) {
        if self.tray_ok {
            self.tray(false);
        }
        unsafe {
            SetWindowLongPtrW(self.panel, GWLP_USERDATA, 0);
            DestroyWindow(self.panel);
            DestroyWindow(self.pet);
        }
    }
}

use super::book::{Op, Page, Switch};
use lumi::{journal::Journal, motion::Act};
enum Row {
    Item(&'static str, Op, bool),
    Group(&'static str, Vec<Row>),
    Gap,
}
fn menu_rows(j: &Journal, pass: bool, hidden: bool, sleeping: bool) -> Vec<Row> {
    use Act::*;
    use Op::*;
    use Row::*;
    let item = |title, op| Item(title, op, false);
    let mut play = vec![
        item("摸摸头", Play(Pet)),
        item("喂一块星星饼干", Play(Snack)),
        item("沿边散步", Play(Walk)),
        item("跳一跳", Play(Crouch)),
        item("追萤火", Play(Hunt)),
        item("一起看星图", Play(Study)),
        item("洗洗脸", Play(Wash)),
        item("趴在这里", Play(Lounge)),
        if sleeping {
            item("叫醒 LUMI", Play(Stretch))
        } else {
            item("睡一觉", Play(Sleep))
        },
    ];
    if j.options.pointer {
        play.push(item("跟着光标玩 14 秒", Play(Follow)));
    }
    let mut options = vec![
        Item("偶尔主动说话", Toggle(Switch::Chatter), j.options.chatter),
        Item("始终置顶", Toggle(Switch::Top), j.options.topmost),
        Item("省电模式", Toggle(Switch::Economy), j.options.economy),
        Gap,
        item("查看对话", Go(Page::Chat)),
        item("记忆册", Go(Page::Memory)),
        item("星图与来信", Go(Page::Atlas)),
        item("应用预测与授权", Go(Page::Prediction)),
        item("桌面与隐私设置", Go(Page::Settings)),
    ];
    let mut rows = vec![
        item("说句话…", Quick),
        Group("一起玩", play),
        item("靠边休息", Side),
        item("找回 LUMI", Home),
        Gap,
        Item("安静陪伴", Toggle(Switch::Quiet), j.options.quiet),
        Item("鼠标穿透", Toggle(Switch::Pass), pass),
    ];
    if j.learning.access().active() {
        rows.push(Group(
            "这个时段的陪伴",
            vec![item("多来陪我", More(true)), item("安静一些", More(false))],
        ));
        options.push(item("暂停行为学习", Pause));
    }
    rows.extend([
        Gap,
        item("打开星光小屋", Go(Page::Home)),
        Group("更多与设置", options),
        item(
            if hidden {
                "显示 LUMI"
            } else {
                "暂时隐藏"
            },
            Hide,
        ),
        item("退出 LUMI", Quit),
    ]);
    rows
}
struct Popup(HMENU);
impl Drop for Popup {
    fn drop(&mut self) {
        unsafe {
            DestroyMenu(self.0);
        }
    }
}
impl Popup {
    fn create(rows: Vec<Row>, commands: &mut Vec<Op>) -> Option<Self> {
        // The root menu owns each attached child. Until AppendMenuW succeeds
        // the RAII guard still owns the child, including on early returns.
        unsafe {
            let h = CreatePopupMenu();
            if h.is_null() {
                return None;
            }
            let menu = Self(h);
            for row in rows {
                let ok = match row {
                    Row::Gap => AppendMenuW(h, MF_SEPARATOR, 0, null()),
                    Row::Item(text, op, checked) => {
                        commands.push(op);
                        let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
                        AppendMenuW(h, flags, commands.len(), wide(text).as_ptr())
                    }
                    Row::Group(text, children) => {
                        let sub = Self::create(children, commands)?;
                        let ok = AppendMenuW(
                            h,
                            MF_POPUP | MF_STRING,
                            sub.0 as usize,
                            wide(text).as_ptr(),
                        );
                        if ok != 0 {
                            std::mem::forget(sub);
                        }
                        ok
                    }
                };
                if ok == 0 {
                    return None;
                }
            }
            Some(menu)
        }
    }
}

pub fn menu(w: &Windows, j: &Journal, pass: bool, hidden: bool, sleeping: bool) -> Option<Op> {
    let mut commands = Vec::new();
    let menu = Popup::create(menu_rows(j, pass, hidden, sleeping), &mut commands)?;
    unsafe {
        SetMenuDefaultItem(menu.0, 1, 0);
        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        SetForegroundWindow(w.pet);
        let index = TrackPopupMenu(
            menu.0,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_WORKAREA,
            at.x,
            at.y,
            0,
            w.pet,
            null(),
        );
        PostMessageW(w.pet, WM_NULL, 0, 0);
        if index > 0 {
            commands.get((index - 1) as usize).copied()
        } else {
            None
        }
    }
}

#[cfg(test)]
mod menu_tests {
    use super::*;
    fn enabled(rows: &[Row], op: Op) -> bool {
        rows.iter().any(|row| match row {
            Row::Item(_, action, _) => *action == op,
            Row::Group(_, sub) => enabled(sub, op),
            Row::Gap => false,
        })
    }
    #[test]
    fn daily_menu_is_compact_and_feedback_requires_active_consent() {
        let mut j = Journal::default();
        for i in 0..3 {
            if i == 1 {
                j.learning.authorize("first.exe, second.exe").unwrap();
            }
            if i == 2 {
                j.learning.pause();
            }
            let rows = menu_rows(&j, false, false, false);
            assert!(rows.len() <= 13);
            assert!(matches!(rows[0], Row::Item(_, Op::Quick, _)));
            for op in [
                Op::Home,
                Op::Side,
                Op::Quit,
                Op::Go(Page::Chat),
                Op::Toggle(Switch::Quiet),
            ] {
                assert!(enabled(&rows, op));
            }
            for op in [Op::More(false), Op::More(true), Op::Pause] {
                assert_eq!(enabled(&rows, op), i == 1);
            }
        }
    }
}
