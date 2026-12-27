mod app;
mod book;
mod desktop;
mod network;
mod shell;
mod surface;
mod vault;
mod whisper;

use std::{ffi::OsStr, os::windows::ffi::OsStrExt};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
fn wide_os(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain([0]).collect()
}

pub fn launch() {
    if let Err(error) = app::run() {
        if std::env::args_os().any(|arg| arg == "--verify" || arg == "--soak") {
            let _ = std::fs::write(".qa/verification-error.txt", error);
        } else {
            shell::error(std::ptr::null_mut(), error);
        }
        std::process::exit(1);
    }
}
