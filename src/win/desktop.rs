//! No window text, hooks, screen pixels or global keystates are needed.
use lumi::{
    habitat::{Area, Ledge},
    learning::band,
};
use std::{
    mem::{size_of, zeroed},
    ptr::null_mut,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::{SystemInformation::GetLocalTime, Threading::*},
    UI::{HiDpi::*, WindowsAndMessaging::*},
};
use zeroize::Zeroize;

#[derive(Clone, Copy, Default)]
pub struct LocalClock {
    pub hour: u8,
    pub minute: u8,
    pub weekend: bool,
}
impl LocalClock {
    pub fn now() -> Self {
        // SAFETY: GetLocalTime fills the whole structure synchronously.
        let mut time: SYSTEMTIME = unsafe { zeroed() };
        unsafe {
            GetLocalTime(&mut time);
        }
        Self {
            hour: time.wHour as u8,
            minute: time.wMinute as u8,
            weekend: time.wDayOfWeek == 0 || time.wDayOfWeek == 6,
        }
    }
    pub fn night(self) -> bool {
        self.hour >= 22 || self.hour < 6
    }
    pub fn band(self) -> usize {
        band(self.hour, self.weekend)
    }
}

pub fn cursor() -> Option<[f32; 2]> {
    let mut p = POINT { x: 0, y: 0 };
    (unsafe { GetCursorPos(&mut p) } != 0).then_some([p.x as f32, p.y as f32])
}
fn area(r: RECT) -> Area {
    Area {
        left: r.left as f32,
        top: r.top as f32,
        right: r.right as f32,
        bottom: r.bottom as f32,
    }
}
#[derive(Clone, Copy)]
pub struct Monitor {
    pub work: Area,
    pub whole: Area,
    pub dpi: u32,
}
pub fn monitor_at(point: [f32; 2]) -> Monitor {
    // Per-monitor DPI aware. Win32 virtual screen coordinates can be negative.
    unsafe {
        let h = MonitorFromPoint(
            POINT {
                x: point[0].round() as i32,
                y: point[1].round() as i32,
            },
            MONITOR_DEFAULTTONEAREST,
        );
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(h, &mut info) == 0 {
            let fallback = Area {
                left: 0.,
                top: 0.,
                right: GetSystemMetrics(SM_CXSCREEN).max(320) as f32,
                bottom: GetSystemMetrics(SM_CYSCREEN).max(280) as f32,
            };
            return Monitor {
                whole: fallback,
                work: fallback,
                dpi: 96,
            };
        }
        let mut dpi = 96;
        let mut y = 96;
        if GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut dpi, &mut y) != 0 {
            dpi = 96;
        }
        Monitor {
            work: area(info.rcWork),
            whole: area(info.rcMonitor),
            dpi: dpi.clamp(72, 384),
        }
    }
}

fn bounds(window: HWND) -> Option<Area> {
    // SAFETY: the rectangle is on our stack. A vanishing HWND is a normal miss.
    unsafe {
        if window.is_null()
            || IsWindowVisible(window) == 0
            || IsIconic(window) != 0
            || window == GetDesktopWindow()
            || window == GetShellWindow()
        {
            return None;
        }
        let mut rect: RECT = zeroed();
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(
            window,
            DWMWA_CLOAKED as u32,
            (&mut cloaked as *mut u32).cast(),
            4,
        ) == 0
            && cloaked != 0
        {
            return None;
        }
        if DwmGetWindowAttribute(
            window,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            (&mut rect as *mut RECT).cast(),
            size_of::<RECT>() as u32,
        ) != 0
            && GetWindowRect(window, &mut rect) == 0
        {
            return None;
        }
        let r = area(rect);
        (r.width() > 140. && r.height() > 82.).then_some(r)
    }
}
pub fn foreground() -> HWND {
    unsafe { GetForegroundWindow() }
}
pub fn fullscreen(fg: HWND, monitor: Monitor) -> bool {
    let m = monitor.whole;
    bounds(fg).is_some_and(|r| {
        r.left <= m.left + 1.
            && r.right >= m.right - 1.
            && r.top <= m.top + 1.
            && r.bottom >= m.bottom - 1.
    })
}
pub fn ledge(fg: HWND, work: Area) -> Option<Ledge> {
    let r = bounds(fg)?;
    if r.top <= work.top || r.top >= work.bottom || r.right < work.left || r.left > work.right {
        return None;
    }
    Some(Ledge {
        id: fg as usize,
        left: r.left.max(work.left),
        right: r.right.min(work.right),
        y: r.top,
    })
}

/// Only called within Learning::poll's opt-in guard. Resolve the one
/// foreground image basename in temporary memory and return a slot, never
/// its path, PID, or the name. No enumeration and no executable is opened.
pub fn match_slot(fg: HWND, names: &[String]) -> Option<usize> {
    if names.is_empty() || fg.is_null() {
        return None;
    }
    let mut pid = 0;
    // SAFETY: the handle asks for metadata query rights only. The UTF-16
    // buffer is sized in code units and cleared on all normal exit paths.
    unsafe {
        if GetWindowThreadProcessId(fg, &mut pid) == 0 || pid == 0 || pid == GetCurrentProcessId() {
            return None;
        }
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut buffer = [0u16; 2048];
        let mut length = buffer.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut length);
        CloseHandle(process);
        let answer = if ok != 0 && length as usize <= buffer.len() {
            let part = buffer[..length as usize]
                .rsplit(|&v| v == 92 || v == 47)
                .next()
                .unwrap_or(&[]);
            let mut basename = String::from_utf16_lossy(part).to_lowercase();
            let slot = names.iter().position(|name| *name == basename);
            basename.zeroize();
            slot
        } else {
            None
        };
        buffer.zeroize();
        answer
    }
}
pub fn enable_dpi() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}
pub fn battery() -> bool {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut status: SYSTEM_POWER_STATUS = unsafe { zeroed() };
    unsafe {
        GetSystemPowerStatus(&mut status) != 0
            && (status.ACLineStatus == 0 || status.SystemStatusFlag != 0)
    }
}
pub fn instance() -> HINSTANCE {
    unsafe { windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null_mut()) }
}
