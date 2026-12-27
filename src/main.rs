#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod win;
#[cfg(windows)]
fn main() {
    win::launch();
}
#[cfg(not(windows))]
fn main() {
    eprintln!("LUMI desktop requires Windows 11. The portable engine and studio can run here.");
}
