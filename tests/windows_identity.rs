//! Use genuine cross-process HWNDs without reading the interactive desktop.
//! The only HWNDs passed to the application matcher come from our anonymous
//! child pipes and must belong to the corresponding test subprocess.
#![cfg(windows)]

#[allow(dead_code)]
#[path = "../src/win/desktop.rs"]
mod desktop;

use lumi::learning::Learning;
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    ptr::null_mut,
};
use windows_sys::Win32::{
    Foundation::HWND,
    System::Threading::CREATE_NO_WINDOW,
    UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, GetWindowThreadProcessId, HWND_MESSAGE,
    },
};

const IMAGES: [&str; 4] = [
    "Lumi-Test-Dawn.exe",
    "Lumi-Test-Noon.exe",
    "Lumi-Test-Dusk.exe",
    "Lumi-Test-Unlisted.exe",
];

fn serve() {
    // SAFETY: STATIC is a system class. A message-only window cannot appear
    // on screen, receive focus, or be mistaken for a user's foreground app.
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            windows_sys::w!("STATIC"),
            std::ptr::null(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            null_mut(),
            null_mut(),
            null_mut(),
        )
    };
    assert!(!hwnd.is_null());
    println!("LUMI_TEST_WINDOW={}", hwnd as usize);
    std::io::stdout().flush().unwrap();
    // The child exits on EOF even if the parent test panics or terminates.
    let _ = std::io::stdin().read(&mut [0u8]);
    // SAFETY: this thread created the message-only window.
    unsafe { DestroyWindow(hwnd) };
}

struct Fixtures {
    root: PathBuf,
    children: Vec<Child>,
}
impl Fixtures {
    fn new(exe: &Path) -> Self {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = exe
            .parent()
            .unwrap()
            .join(format!("identity-test-{}-{stamp}", std::process::id()));
        fs::create_dir(&root).unwrap();
        Self {
            root,
            children: vec![],
        }
    }
    fn launch(&mut self, exe: &Path, name: &str) -> HWND {
        let path = self.root.join(name);
        fs::copy(exe, &path).unwrap();
        let process = Command::new(path)
            .args(["--exact", "whitelisted_test_windows", "--nocapture"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        self.children.push(process);
        let child = self.children.last_mut().unwrap();
        let hwnd = BufReader::new(child.stdout.as_mut().unwrap())
            .lines()
            .map_while(Result::ok)
            .find_map(|line| {
                let (_, value) = line.split_once("LUMI_TEST_WINDOW=")?;
                value.trim().parse::<usize>().ok()
            })
            .expect("test process did not supply its own window") as HWND;
        let mut pid = 0;
        // SAFETY: data comes directly from this child. Independently require
        // the child's exact PID before the first call to the real matcher.
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        assert_eq!(child.id(), pid);
        hwnd
    }
}
impl Drop for Fixtures {
    fn drop(&mut self) {
        for child in &mut self.children {
            drop(child.stdin.take());
            let _ = child.wait();
        }
        for image in IMAGES {
            let _ = fs::remove_file(self.root.join(image));
        }
        let _ = fs::remove_dir(&self.root);
    }
}

#[test]
fn whitelisted_test_windows() {
    let exe = std::env::current_exe().unwrap();
    if exe
        .file_name()
        .is_some_and(|name| IMAGES.iter().any(|image| name == *image))
    {
        return serve();
    }
    let mut children = Fixtures::new(&exe);
    let windows = IMAGES.map(|name| children.launch(&exe, name));
    let mut learning = Learning::default();
    let mut t = 0.;
    assert!(!learning.poll(t, 3, |_| panic!("unexpected query")));
    let mut observe = |learning: &mut Learning, slot: usize| {
        t += 1.;
        learning.poll(t, 3, |names| desktop::match_slot(windows[slot], names))
    };
    learning.authorize(&IMAGES[..3].join(",")).unwrap();
    for slot in (0..24).map(|i| i % 3) {
        assert!(!observe(&mut learning, slot));
        assert!(!observe(&mut learning, slot));
        assert!(observe(&mut learning, slot));
        assert_eq!(learning.current(), Some(slot));
    }
    assert_eq!(learning.scores().events, 24);
    assert_eq!(learning.scores().scored, 19);
    assert_eq!(learning.forecast().unwrap().ranked[0].0, 0);
    assert!(!observe(&mut learning, 3));
    assert!(learning.current().is_none() && learning.forecast().is_none());
    assert!(!observe(&mut learning, 0));
    assert!(!observe(&mut learning, 0));
    assert!(observe(&mut learning, 0));
    assert_eq!(learning.scores().scored, 19);
    assert_eq!(learning.scores().switches, 23);
    let persisted = serde_json::to_string(&learning).unwrap();
    assert!(!persisted.to_lowercase().contains("unlisted"));
    assert!(!persisted.contains("identity-test-"));
    learning.pause();
    assert!(!learning.poll(t + 1., 3, |_| panic!("query during pause")));
    assert_eq!(learning.scores().events, 25);
    learning.forget();
    assert!(!learning.poll(t + 2., 3, |_| panic!("query after revocation")));
    assert_eq!(learning.scores().events, 0);
    assert!(learning.access().names().is_empty());
}
