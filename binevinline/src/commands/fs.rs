use std::fs;
use std::path::Path;
use reqwest::blocking::Client;
use crate::telegram::api::{send_message, escape_html};

pub fn list_dir(client: &Client, args: &str) {
    let path = if args.is_empty() { "." } else { args };
    let mut result = String::new();
    
    match fs::read_dir(path) {
        Ok(entries) => {
            result.push_str(&format!("<b>Directory:</b> <code>{}</code>\n\n", escape_html(path)));
            for entry in entries.flatten() {
                let meta = entry.metadata().ok();
                let is_dir = meta.as_ref().map_or(false, |m| m.is_dir());
                let size = meta.as_ref().map_or(0, |m| m.len());
                let name = entry.file_name().to_string_lossy().to_string();
                
                if is_dir {
                    result.push_str(&format!("📁 <code>{}/</code>\n", escape_html(&name)));
                } else {
                    result.push_str(&format!("📄 <code>{}</code> ({} bytes)\n", escape_html(&name), size));
                }
            }
        }
        Err(e) => {
            result = format!("<b>Error:</b> <pre>{}</pre>", escape_html(&e.to_string()));
        }
    }
    send_message(client, &result);
}

pub fn remove(client: &Client, args: &str) {
    if args.is_empty() { return send_message(client, "<b>Error:</b> <pre>Usage: #rm &lt;path&gt;</pre>"); }
    let path = Path::new(args);
    
    let res = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };

    match res {
        Ok(_) => send_message(client, &format!("<b>Deleted:</b> <pre>{}</pre>", escape_html(args))),
        Err(e) => send_message(client, &format!("<b>Error:</b> <pre>{}</pre>", escape_html(&e.to_string()))),
    }
}

pub fn rename(client: &Client, args: &str) {
    let parts: Vec<&str> = args.splitn(2, '|').collect();
    if parts.len() < 2 { return send_message(client, "<b>Error:</b> <pre>Usage: #mv &lt;src&gt;|&lt;dst&gt;</pre>"); }
    
    let src = parts[0].trim();
    let dst = parts[1].trim();

    match fs::rename(src, dst) {
        Ok(_) => send_message(client, &format!("<b>Renamed:</b> <pre>{} -> {}</pre>", escape_html(src), escape_html(dst))),
        Err(e) => send_message(client, &format!("<b>Error:</b> <pre>{}</pre>", escape_html(&e.to_string()))),
    }
}