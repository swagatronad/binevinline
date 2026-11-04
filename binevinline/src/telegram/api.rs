use reqwest::blocking::{Client, multipart};
use crate::config;

pub fn send_message(client: &Client, text: &str) {
    let url = format!("https://api.telegram.org/bot{}/sendMessage", config::bot_token());
    let chat = config::chat_id();
    let _ = client.post(&url)
        .form(&[("chat_id", chat.as_str()), ("text", text), ("parse_mode", "HTML")])
        .send();
}

pub fn send_file(client: &Client, path: &str) {
    let url = format!("https://api.telegram.org/bot{}/sendDocument", config::bot_token());
    if let Ok(part) = multipart::Part::file(path) {
        let form = multipart::Form::new()
            .text("chat_id", config::chat_id())
            .part("document", part);
        let _ = client.post(&url).multipart(form).send();
    }
}

pub fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
