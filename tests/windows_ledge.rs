//! Exercise actual DWM/Win32 frame geometry without observing the foreground,
//! injecting input, showing pixels, taking focus, or moving a user's window.
#![cfg(windows)]
#[allow(dead_code)]
#[path = "../src/win/desktop.rs"]
mod desktop;

use lumi::{
    habitat::{Area, Environment, World},
    life::Life,
};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Dwm::DwmFlush,
    UI::{HiDpi::*, WindowsAndMessaging::*},
};

struct TestWindow(HWND, DPI_AWARENESS_CONTEXT);

impl TestWindow {
    fn new() -> Self {
        // SAFETY: the standard system window class has no application callback
        // and accepts a null title. It starts hidden and cannot receive focus.
        unsafe {
            let context = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT,
                windows_sys::w!("STATIC"),
                null(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                null_mut(),
                null(),
            );
            let window = Self(hwnd, context);
            assert!(!hwnd.is_null());
            assert_ne!(SetLayeredWindowAttributes(hwnd, 0, 0, LWA_ALPHA), 0);
            window
        }
    }
    fn place(&self, x: i32, y: i32) {
        // SAFETY: only our owned window changes, behind every visible app.
        // Alpha stays at zero even when IsWindowVisible becomes true.
        unsafe {
            assert_ne!(
                SetWindowPos(
                    self.0,
                    HWND_BOTTOM,
                    x,
                    y,
                    380,
                    157,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW
                ),
                0
            );
            DwmFlush();
        }
    }
}
impl Drop for TestWindow {
    fn drop(&mut self) {
        // SAFETY: both resources belong to the current test thread.
        unsafe {
            if !self.0.is_null() {
                DestroyWindow(self.0);
            }
            if !self.1.is_null() {
                SetThreadDpiAwarenessContext(self.1);
            }
        }
    }
}

#[test]
fn live_window_moves_then_releases_the_supporting_edge() {
    let window = TestWindow::new();
    let mut env = Environment::default();
    assert!(desktop::ledge(window.0, env.area).is_none());
    window.place(255, 380);
    env.edge = desktop::ledge(window.0, env.area);
    let first = env
        .edge
        .expect("Windows should supply our test window geometry");
    assert_eq!(first.id, window.0 as usize);
    assert!((first.y - 380.).abs() < 2.);
    let mut world = World::new(env, 36);
    let mut life = Life::default();
    world.drag(env, [435., 230.], [0., 0.]);
    world.release(env);
    for _ in 0..120 {
        world.tick(&mut life, env, 1. / 60.);
        if world.perch.is_some() {
            break;
        }
    }
    assert_eq!(world.perch, env.edge);
    let original_x = world.x;
    window.place(328, 351);
    env.edge = desktop::ledge(window.0, env.area);
    let next = env.edge.unwrap();
    world.tick(&mut life, env, 0.05);
    assert_eq!(world.perch, env.edge);
    assert_eq!(world.y, next.y);
    assert!((world.x - original_x - 73.).abs() < 2.);

    // Check the detector against a synthetic monitor exactly the size of
    // our small surface, without ever covering the actual display.
    let mut monitor = desktop::Monitor {
        whole: Area {
            left: 328.,
            top: 351.,
            right: 708.,
            bottom: 508.,
        },
        work: env.area,
        dpi: 96,
    };
    assert!(desktop::fullscreen(window.0, monitor));
    monitor.whole.right += 16.;
    assert!(!desktop::fullscreen(window.0, monitor));

    // SAFETY: our test owns this window for the full scope.
    unsafe { ShowWindow(window.0, SW_HIDE) };
    env.edge = desktop::ledge(window.0, env.area);
    assert!(env.edge.is_none());
    for _ in 0..120 {
        world.tick(&mut life, env, 1. / 60.);
        if world.y == env.area.bottom {
            break;
        }
    }
    assert!(world.perch.is_none());
    assert_eq!(world.y, env.area.bottom);
}
