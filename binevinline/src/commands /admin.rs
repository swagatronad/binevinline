use std::process::Command;
use reqwest::blocking::Client;
use crate::telegram::send_message;   // BUGFIX #2: was undefined without pub use in mod.rs

pub fn shutdown(client: &Client) {
    let _ = Command::new("shutdown").args(&["/s", "/t", "0"]).spawn();
    let _ = send_message(client, "<b>Shutdown</b>\n<pre>initiated</pre>");
}

pub fn reboot(client: &Client) {
    let _ = Command::new("shutdown").args(&["/r", "/t", "0"]).spawn();
    let _ = send_message(client, "<b>Reboot</b>\n<pre>initiated</pre>");
}

pub fn kill(client: &Client) {
    let _ = send_message(client, "<b>Self-destruct</b>\n<pre>initiated</pre>");
    std::process::exit(0);
}