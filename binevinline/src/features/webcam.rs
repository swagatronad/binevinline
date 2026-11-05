// webcam via PowerShell WIA COM with -STA flag (single-threaded apartment for COM)
pub fn take_photo() -> Option<String> {
    let ps = r#"try {
        $mgr = New-Object -ComObject WIA.DeviceManager
        $dev = $mgr.Devices | Where-Object { $_.Type -eq 1 } | Select-Object -First 1
        if ($dev) {
            $item = $dev.Items | Select-Object -First 1
            $img = $item.Transfer()
            $img.SaveFile('C:\Windows\Temp\cam.png')
        }
    } catch {}"#;
    let result = std::process::Command::new("powershell")
        .args(["-STA", "-NoProfile", "-Command", ps])
        .output();
    let path = "C:\\Windows\\Temp\\cam.png";
    match result {
        Ok(_) if std::path::Path::new(path).exists() => Some(path.to_string()),
        _ => None,
    }
}
