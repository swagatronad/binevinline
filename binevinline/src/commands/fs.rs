use std::fs;
use std::path::Path;
use std::process::Command;
use reqwest::blocking::Client;
use crate::telegram::api::{send_message, escape_html};

pub fn list_dir(client: &Client, args: &str) {
    let path = if args.is_empty() { "." } else { args };
    let mut result = String::new();
    match fs::read_dir(path) {
        Ok(entries) => {
            result.push_str(&format!("<b>Dir:</b> <code>{}</code>\n\n", escape_html(path)));
            for entry in entries.flatten() {
                let meta = entry.metadata().ok();
                let is_dir = meta.as_ref().map_or(false, |m| m.is_dir());
                let size = meta.as_ref().map_or(0, |m| m.len());
                let name = entry.file_name().to_string_lossy().to_string();
                if is_dir {
                    result.push_str(&format!("[D] <code>{}/</code>\n", escape_html(&name)));
                } else {
                    result.push_str(&format!("[F] <code>{}</code> ({}B)\n", escape_html(&name), size));
                }
            }
        }
        Err(e) => { result = format!("<b>Error:</b> <pre>{}</pre>", escape_html(&e.to_string())); }
    }
    send_message(client, &result);
}

// FIX: file delete via cmd del/rmdir — more reliable than std::fs
pub fn remove(client: &Client, args: &str) {
    if args.is_empty() { return send_message(client, "<b>Error:</b> <pre>Usage: #rm &lt;path&gt;</pre>"); }
    let path = Path::new(args);
    let cmd = if path.is_dir() {
        format!("rmdir /S /Q \"{}\"", args)
    } else {
        format!("del /F /Q \"{}\"", args)
    };
    let out = Command::new("cmd.exe").args(["/C", &cmd]).output();
    match out {
        Ok(o) if o.status.code() == Some(0) => {
            send_message(client, &format!("<b>Deleted:</b> <pre>{}</pre>", escape_html(args)));
        }
        Ok(o) => {
            let e = String::from_utf8_lossy(&o.stderr);
            send_message(client, &format!("<b>Error:</b> <pre>{}{}</pre>", escape_html(args), escape_html(&e)));
        }
        Err(e) => send_message(client, &format!("<b>Error:</b> <pre>{}</pre>", escape_html(&e.to_string()))),
    }
}

pub fn rename(client: &Client, args: &str) {
    let parts: Vec<&str> = args.splitn(2, '|').collect();
    if parts.len() < 2 { return send_message(client, "<b>Error:</b> <pre>Usage: #mv &lt;src&gt;|&lt;dst&gt;</pre>"); }
    let src = parts[0].trim();
    let dst = parts[1].trim();
    match fs::rename(src, dst) {
        Ok(_) => send_message(client, &format!("<b>Moved:</b> <pre>{} -&gt; {}</pre>", escape_html(src), escape_html(dst))),
        Err(e) => send_message(client, &format!("<b>Error:</b> <pre>{}</pre>", escape_html(&e.to_string()))),
    }
}
