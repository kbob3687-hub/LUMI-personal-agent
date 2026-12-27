//! Only compiled by the test harness. Scripted input goes to this isolated
//! App instance. Every exported pixel comes from the program's own DIBs or
//! the test's own scratch window. No desktop capture, profile or SendInput.
use super::*;
use crate::win::{surface::Font, wide};
use lumi::habitat::{Area, Ledge};
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{BufWriter, Write},
    mem::zeroed,
    path::{Path, PathBuf},
    ptr::null,
    time::Duration,
};
use windows_sys::Win32::Graphics::Gdi::*;

const FPS: usize = 30;
const DT: f32 = 1. / FPS as f32;

fn ease(t: f32) -> f32 {
    let a = t.clamp(0., 1.);
    a * a * (3. - 2. * a)
}
fn tween(i: usize, a: usize, b: usize) -> f32 {
    ease(i.saturating_sub(a) as f32 / (b - a) as f32)
}
fn mix(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}
fn file(n: usize, tag: &str) -> PathBuf {
    format!(".qa/film/{tag}{n:04}.png").into()
}

type Line = [i32; 16];
fn window_path(i: usize, work: Area) -> [f32; 2] {
    let k = tween(i, 718, 774);
    [
        work.left + work.width() * (0.405 - 0.108 * k),
        work.top + work.height() * (0.515 - 0.095 * k),
    ]
}
struct Fixture(HWND);
impl Drop for Fixture {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}
/// Exercise actual DWM dimensions as a separate, normal framed test window
/// moves. Record geometry in advance so it needn't stay open during encoding.
fn note_window(work: Area, dpi: u32) -> Vec<Option<Ledge>> {
    let s = dpi as f32 / 96.;
    let px = |x: f32| (x * s).round() as i32;
    let font = Font::new(px(16.), false, false);
    let mut path = vec![None; 60 * FPS];
    let (w, h) = ((work.width() * 0.46) as i32, (work.height() * 0.39) as i32);
    let [x, y] = window_path(600, work);
    // SAFETY: this thread owns both controls and the memory DC. No system
    // desktop or third-party window DC is ever acquired.
    unsafe {
        let host = Fixture(CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            wide("STATIC").as_ptr(),
            wide("晚风    ·    演示便笺").as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            x as i32,
            y as i32,
            w,
            h,
            null_mut(),
            null_mut(),
            desktop::instance(),
            null(),
        ));
        assert!(!host.0.is_null());
        let mut client: RECT = zeroed();
        GetClientRect(host.0, &mut client);
        let body = CreateWindowExW(
            0,wide("EDIT").as_ptr(),
            wide("\r\n     今天想做的三件小事\r\n\r\n     01    给窗边的薄荷浇水\r\n\r\n     02    画一张星空明信片\r\n\r\n     03    晚饭后，去河边散步").as_ptr(),
            WS_CHILD | WS_VISIBLE | ES_READONLY as u32 | ES_MULTILINE as u32,
            0,0,client.right,client.bottom,host.0,null_mut(),desktop::instance(),null()
        );
        assert!(!body.is_null());
        SendMessageW(body, WM_SETFONT, font.0 as usize, 1);
        ShowWindow(host.0, SW_SHOWNOACTIVATE);
        UpdateWindow(host.0);
        let mut first: Option<Ledge> = None;
        for (n, slot) in path.iter_mut().enumerate().take(796).skip(600) {
            let [x, y] = window_path(n, work);
            if (719..=774).contains(&n) {
                SetWindowPos(
                    host.0,
                    null_mut(),
                    x.round() as i32,
                    y.round() as i32,
                    0,
                    0,
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOSIZE,
                );
            }
            let edge = desktop::ledge(host.0, work).expect("visible fixture");
            *slot = Some(edge);
            if first.is_none() {
                first = Some(edge);
                let mut r: RECT = zeroed();
                GetWindowRect(host.0, &mut r);
                let mut p = POINT { x: 0, y: 0 };
                ClientToScreen(host.0, &mut p);
                let image = Surface::new(r.right - r.left, r.bottom - r.top).unwrap();
                SendMessageW(
                    host.0,
                    WM_PRINT,
                    image.dc as usize,
                    (PRF_CLIENT | PRF_NONCLIENT | PRF_ERASEBKGND | PRF_CHILDREN) as isize,
                );
                image.png(Path::new(".qa/film/note.png"), true).unwrap();
                let page = Surface::new(client.right, client.bottom).unwrap();
                SendMessageW(
                    body,
                    WM_PRINTCLIENT,
                    page.dc as usize,
                    (PRF_CLIENT | PRF_ERASEBKGND) as isize,
                );
                page.png(Path::new(".qa/film/paper.png"), true).unwrap();
                fs::write(
                    ".qa/film/note.txt",
                    format!(
                        "{} {} {} {} {} {}",
                        edge.left as i32 - r.left,
                        edge.y as i32 - r.top,
                        (edge.right - edge.left) as i32,
                        r.bottom - r.top - (edge.y as i32 - r.top),
                        p.x - r.left,
                        p.y - r.top
                    ),
                )
                .unwrap();
            }
        }
        let end = path[795].unwrap();
        assert!((first.unwrap().left - end.left).abs() > work.width() * 0.08);
        ShowWindow(host.0, SW_HIDE);
        assert!(desktop::ledge(host.0, work).is_none());
    }
    path
}

fn message(app: &mut App, h: HWND, id: u32, wp: usize, lp: isize) {
    let mut msg: MSG = unsafe { zeroed() };
    msg.hwnd = h;
    msg.message = id;
    msg.wParam = wp;
    msg.lParam = lp;
    assert!(app.dispatch(msg).unwrap());
}
fn at(app: &mut App, pos: [f32; 2], msg: u32) {
    let mut r: RECT = unsafe { zeroed() };
    assert_ne!(unsafe { GetWindowRect(app.windows.pet, &mut r) }, 0);
    let x = (pos[0].round() as i32 - r.left) as i16 as u16 as isize;
    let y = (pos[1].round() as i32 - r.top) as i16 as u16 as isize;
    message(app, app.windows.pet, msg, 0, x | (y << 16));
}
fn act(app: &mut App, a: Act) {
    app.world.interact(&mut app.data.life, a);
}
fn advance(app: &mut App) {
    app.world.tick(&mut app.data.life, app.env, DT);
    app.frame = app.rig.frame(app.world.signal(&app.data.life, app.env), DT);
}
fn set_scene(app: &mut App, x: f32, a: Act) {
    app.collapse();
    app.speech = None;
    app.env.pointer = None;
    app.env.edge = None;
    app.world.home(app.env);
    app.world.x = app.env.area.left + app.env.area.width() * x;
    app.world.face = -1.;
    act(app, a);
    for _ in 0..22 {
        advance(app);
    }
}
fn head(app: &App) -> [f32; 2] {
    [
        app.world.x - 15. * app.env.scale,
        app.world.y - (143. - 64. * app.frame.lie) * app.env.scale,
    ]
}
fn held(
    app: &mut App,
    i: usize,
    start: usize,
    end: usize,
    to: [f32; 2],
    from: &mut [f32; 2],
) -> [f32; 2] {
    if i == start {
        *from = head(app);
        at(app, *from, WM_LBUTTONDOWN);
    }
    let k = tween(i, start, end - 6);
    let mut p = mix(*from, to, k);
    p[1] -= app.env.area.height() * 0.095 * (std::f32::consts::PI * k).sin();
    if i > start && i < end {
        if let Some(d) = app.drag.as_mut() {
            d.at = Instant::now() - Duration::from_secs_f32(DT);
        }
        at(app, p, WM_MOUSEMOVE);
        if i > end - 6 {
            // The deterministic film's final six stationary frames represent
            // a 200 ms pause regardless of the rendering machine's speed.
            if let Some(d) = app.drag.as_mut() {
                d.at = Instant::now() - Duration::from_millis(200);
            }
        }
    }
    if i == end {
        at(app, p, WM_LBUTTONUP);
    }
    p
}
fn compose(q: &Quick, i: usize, start: usize, end: usize, words: &str) {
    let count = words.chars().count();
    let len = ((i.saturating_sub(start) as f32 / (end - start) as f32).clamp(0., 1.) * count as f32)
        .ceil() as usize;
    q.stage(&words.chars().take(len).collect::<String>(), &file(i, "q"))
        .unwrap();
}
fn arrow(app: &App) -> [f32; 2] {
    let q = app.quick.as_ref().unwrap();
    let s = Anchor::scale_for(app.env.area, app.monitor.dpi);
    [q.pos.left as f32 + 229. * s, q.pos.top as f32 + 23. * s]
}
fn send(app: &mut App, enter: bool) {
    let q = app.quick.as_ref().unwrap();
    if enter {
        message(app, q.edit, WM_KEYDOWN, VK_RETURN as usize, 0);
    } else {
        let hwnd = q.hwnd();
        let s = Anchor::scale_for(app.env.area, app.monitor.dpi);
        let pos = (229. * s) as isize | (((23. * s) as isize) << 16);
        message(app, hwnd, WM_LBUTTONDOWN, 1, pos);
        message(app, hwnd, WM_LBUTTONUP, 0, pos);
    }
    assert!(app.quick.is_none() && app.speech.is_some() && app.panel.is_none());
}

/// Output frames follow a fixed clock so slow encoding never changes jump
/// height, the walk cycle or any event order. All messages target this app.
#[test]
#[ignore = "explicit native studio session, see docs/film.md"]
fn desktop_film() {
    desktop::enable_dpi();
    fs::create_dir_all(".qa/film").unwrap();
    let check = verify::Check::parse(["lumi", "--verify"].into_iter().map(OsString::from))
        .unwrap()
        .unwrap();
    let mut app = prepare(Some(check), None, Journal::default()).unwrap();
    assert!(app.vault.is_none() && !app.data.learning.access().active() && app.provider.is_none());
    let area = app.monitor.work;
    let whole = app.monitor.whole;
    let dpi = app.monitor.dpi;
    let s = app.env.scale;
    let (w, h) = (area.width(), area.height());
    assert!(w >= 1024. && h >= 660., "use a display at least 1024 x 660");
    let edges = note_window(area, dpi);
    app.env.night = false;
    let mut table = BufWriter::new(File::create(".qa/film/sequence.tsv").unwrap());
    writeln!(
        &mut table,
        "{} {} {} {} {} {}",
        area.left,
        area.top,
        w,
        h,
        whole.bottom - area.bottom,
        dpi
    )
    .unwrap();
    let mut from = [0.; 2];
    let mut dest = [0.; 2];
    let hidden = [-10000., -10000.];
    let mut pointer = hidden;
    let mut portrait = art::Renderer::default();
    let mut pos = app.world.x;
    let mut grabs = 0;
    for (i, edge) in edges.into_iter().enumerate() {
        let mut line: Line = [-10000; 16];
        line[0] = i as i32;
        let t = i as f64 / FPS as f64;
        let now = t + if i >= 840 { 500. } else { 0. };
        app.started = Instant::now() - Duration::from_secs_f64(now);
        let close = i < 150 || (840..1050).contains(&i) || i >= 1290;
        let mut down = false;
        if close {
            pointer = hidden;
        }
        match i {
            0 => {
                act(&mut app, Act::Sleep);
                for _ in 0..82 {
                    advance(&mut app);
                }
            }
            14 => act(&mut app, Act::Stretch),
            85 => act(&mut app, Act::Wave),
            150 => {
                app.world = World::new(app.env, 17);
                app.rig = Animator::new(122);
                app.voice = Voice::default();
                app.speech = None;
                pos = app.world.x;
                pointer = [pos - 450. * s, area.bottom - 490. * s];
                for _ in 0..5 {
                    advance(&mut app);
                }
            }
            201 => {
                act(&mut app, Act::Walk);
            }
            241 => {
                let p = head(&app);
                dest = [
                    area.right - 170. * s + (p[0] - app.world.x),
                    area.top + h * 0.59 + (p[1] - app.world.y),
                ];
            }
            299 => {
                assert_eq!(app.world.side(), 1.);
                assert!(app.quick.is_none() && app.speech.is_some());
                grabs += 1;
                from = pointer;
            }
            370 => from = pointer,
            391 | 1066 | 1178 => {
                from = head(&app);
                at(&mut app, from, WM_LBUTTONDOWN);
            }
            395 | 1070 | 1182 => {
                at(&mut app, from, WM_LBUTTONUP);
                assert!(app.quick.is_some() && app.panel.is_none());
            }
            470 => {
                pointer = arrow(&app);
                send(&mut app, false);
                from = pointer;
            }
            520 => {
                assert!(app.world.side() == 0. && app.world.y == area.bottom);
                act(&mut app, Act::Walk);
            }
            600 => {
                set_scene(&mut app, 0.89, Act::Listen);
                from = [area.left + w * 0.76, area.top + h * 0.68];
            }
            635 => {
                let p = head(&app);
                let e = edge.unwrap();
                dest = [
                    e.left + (e.right - e.left) * 0.65 + p[0] - app.world.x,
                    e.y + p[1] - app.world.y,
                ];
            }
            688 => {
                assert!(
                    app.world.perch.is_some(),
                    "window landing at {} {}",
                    app.world.x,
                    app.world.y
                );
                grabs += 1;
                from = pointer;
            }
            775 => {
                let e = edge.unwrap();
                assert!(app.world.perch.is_some() && (app.world.y - e.y).abs() < 2.);
            }
            826 => {
                assert_eq!(app.world.y, area.bottom);
                assert!(app.world.perch.is_none());
            }
            840 => {
                set_scene(&mut app, 0.68, Act::Listen);
                app.voice = Voice::default();
                app.voice.later(0.);
            }
            856 => act(&mut app, Act::Hunt),
            862 => assert!(app.speech.is_some()),
            1014 => act(&mut app, Act::Wave),
            1050 => {
                set_scene(&mut app, 0.746, Act::Listen);
                from = [app.world.x - 320. * s, area.bottom - 55. * s];
            }
            1120 | 1223 => {
                send(&mut app, true);
                from = pointer;
            }
            1170 => {
                assert_eq!(app.data.notes.nickname(), Some("小满"));
                from = pointer;
            }
            1240 => assert!(app.ui.messages.last().unwrap().text.contains("小满")),
            1290 => set_scene(&mut app, 0.74, Act::Study),
            1530 => set_scene(&mut app, 0.74, Act::Lounge),
            1580 => act(&mut app, Act::Sleep),
            _ => (),
        }
        match i {
            150..=240 => {
                pointer = mix(
                    [pos - 530. * s, area.bottom - 492. * s],
                    head(&app),
                    tween(i, 169, 238),
                );
            }
            241..=298 => {
                pointer = held(&mut app, i, 241, 298, dest, &mut from);
                down = i < 298;
            }
            299..=369 => {
                pointer = mix(
                    from,
                    [area.right - 549. * s, area.top + h * 0.71],
                    tween(i, 302, 339),
                )
            }
            370..=390 => pointer = mix(from, head(&app), tween(i, 370, 391)),
            391..=394 | 1066..=1069 | 1178..=1181 => {
                pointer = from;
                down = true;
            }
            395..=469 => {
                pointer = mix(from, arrow(&app), tween(i, 411, 465));
                down = i >= 466;
            }
            471..=599 => {
                pointer = mix(
                    from,
                    [area.right - 880. * s, area.top + h * 0.68],
                    tween(i, 475, 520),
                )
            }
            600..=634 => pointer = mix(from, head(&app), tween(i, 600, 634)),
            635..=687 => {
                pointer = held(&mut app, i, 635, 687, dest, &mut from);
                down = i < 687;
            }
            688..=795 => {
                let e = edge.unwrap();
                let point = [
                    e.left + (e.right - e.left) * 0.36,
                    e.y + 15. * dpi as f32 / 96.,
                ];
                pointer = mix(from, point, tween(i, 688, 716));
                down = (717..=774).contains(&i);
                if i >= 775 {
                    pointer = mix(
                        point,
                        [
                            e.right - 13. * dpi as f32 / 96.,
                            e.y + 18. * dpi as f32 / 96.,
                        ],
                        tween(i, 775, 792),
                    );
                    down = i >= 793;
                }
            }
            796..=839 => {
                if i == 796 {
                    from = pointer;
                }
                pointer = mix(
                    from,
                    [area.left + w * 0.85, area.bottom - 266. * s],
                    tween(i, 796, 822),
                );
            }
            1050..=1065 => pointer = mix(from, head(&app), tween(i, 1050, 1065)),
            1070..=1119 | 1182..=1222 => {
                let start = if i < 1170 { 1070 } else { 1182 };
                pointer = mix(
                    from,
                    [app.world.x - 248. * s, area.bottom - 165. * s],
                    tween(i, start, start + 18),
                );
            }
            1170..=1177 => pointer = mix(from, head(&app), tween(i, 1170, 1178)),
            _ => (),
        }
        if (600..840).contains(&i) {
            app.env.edge = edge;
            if let Some(edge) = edge {
                line[13] = edge.left as i32;
                line[14] = edge.y as i32;
            }
        }
        app.env.pointer = (pointer != hidden).then_some(pointer);
        advance(&mut app);
        if !close {
            app.paint_pet().unwrap();
            let pet = app.pet.as_ref().unwrap();
            pet.png(&file(i, "p"), false).unwrap();
            let mut r: RECT = unsafe { zeroed() };
            unsafe {
                GetWindowRect(app.windows.pet, &mut r);
            }
            line[1..5].copy_from_slice(&[r.left, r.top, r.right - r.left, r.bottom - r.top]);
        } else {
            let scale = if (1290..1530).contains(&i) {
                1.25
            } else {
                2.05
            };
            let img = portrait.paint(app.frame, scale);
            img.save_png(file(i, "p")).unwrap();
            line[1..5].copy_from_slice(&[0, 0, img.width() as i32, img.height() as i32]);
        }
        if (150..1290).contains(&i) {
            app.nearby_tick(now, true, false);
        }
        line[5] = pointer[0].round() as i32;
        line[6] = pointer[1].round() as i32;
        line[7] = down as i32;
        if let Some(q) = &app.quick {
            line[8] = q.pos.left;
            line[9] = q.pos.top;
            if i < 1050 {
                compose(q, i, 408, 444, "跳下来");
            } else if i < 1170 {
                compose(q, i, 1075, 1109, "记住 叫我 小满");
            } else {
                compose(q, i, 1186, 1210, "我叫什么");
            }
        }
        if let Some(b) = &app.speech {
            let (x, y, a) = b.placement().unwrap();
            line[10..13].copy_from_slice(&[x, y, a as i32]);
            b.snapshot(&file(i, "b")).unwrap();
        }
        line[15] = app.world.act() as i32;
        for value in line {
            write!(&mut table, "{value} ").unwrap();
        }
        writeln!(&mut table).unwrap();
        if i % 150 == 0 {
            println!("frame {i}, {}", app.world.act().label());
        }
    }
    table.flush().unwrap();
    assert_eq!(grabs, 2);
    cycle_popups(&mut app);
    assert!(
        app.panel.is_none()
            && app.quick.is_none()
            && app.provider.is_none()
            && !app.data.learning.access().active()
    );
    unsafe {
        KillTimer(app.windows.pet, 1);
    }
}

/// Hidden EDIT, font, GDI surface and layered window lifetimes are the same
/// as in normal use. Compare settled object counts, not process startup.
fn cycle_popups(app: &mut App) {
    fn counts() -> (u32, u32, u32) {
        use windows_sys::Win32::System::Threading::*;
        // SAFETY: all measurements are of the test process itself.
        unsafe {
            GdiFlush();
            let p = GetCurrentProcess();
            let mut handles = 0;
            assert_ne!(GetProcessHandleCount(p, &mut handles), 0);
            (
                GetGuiResources(p, GR_GDIOBJECTS),
                GetGuiResources(p, GR_USEROBJECTS),
                handles,
            )
        }
    }
    let mut reference = None;
    for i in 0..132 {
        app.start_quick(Some(Act::Pet));
        let q = app.quick.as_ref().unwrap();
        let h = q.hwnd();
        let edit = q.edit;
        assert!(app.speech.is_some());
        match i % 4 {
            0 => message(app, edit, WM_KEYDOWN, VK_ESCAPE as usize, 0),
            1 => message(app, h, shell::BLUR, 0, 0),
            k => {
                unsafe {
                    SendMessageW(edit, WM_SETTEXT, 0, wide("你好").as_ptr() as isize);
                }
                send(app, k == 2);
            }
        }
        app.speech = None;
        assert!(app.quick.is_none() && !app.world.typing && app.panel.is_none());
        unsafe {
            assert_eq!(IsWindow(edit), 0);
            assert_eq!(IsWindow(h), 0);
        }
        if i == 11 {
            reference = Some(counts());
        }
        if (i + 1) % 40 == 12 {
            let floor = reference.unwrap();
            let now = counts();
            println!(
                "popup cycles {}: GDI {}, USER {}, handles {}",
                i + 1,
                now.0,
                now.1,
                now.2
            );
            assert!(now.0 <= floor.0 + 1 && now.1 <= floor.1 + 1 && now.2 <= floor.2 + 3);
        }
    }
}
