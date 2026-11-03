
use std::process::Command;
use std::env;

// BUGFIX #17: was 12 separate powershell launches (~6-12s startup).
//   now one cmd /C batch that emits all values line-by-line, parsed here.
fn collect_all() -> Vec<String> {
    let script = r#"
@echo off
powershell -NoProfile -Command "
 $os = Get-CimInstance Win32_OperatingSystem
 $cs = Get-CimInstance Win32_ComputerSystem
 $cpu = Get-CimInstance Win32_Processor
 $gpu = Get-CimInstance Win32_VideoController
 $ip = (Get-NetIPAddress -AddressFamily IPv4 | Where-Object {$_.InterfaceAlias -notmatch 'Loopback'}).IPAddress
 $pub = (Invoke-RestMethod -Uri 'https://api.ipify.org?format=json' -UseBasicParsing).ip
 $ssid = (netsh wlan show interfaces | Select-String 'SSID' | Select-Object -First 1) -replace '.*SSID\s*:\s*',''
 $geo = if($pub) { try { $r = Invoke-RestMethod -Uri \"http://ip-api.com/json/$pub\"; \"$($r.lat), $($r.lon)\" } catch { 'Unknown' } } else { 'Unknown' }
 $adm = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
 $b = Get-CimInstance Win32_Battery
 $bat = if($b) { \"$($b.EstimatedChargeRemaining)% ($($b.BatteryStatus))\" } else { 'None (Desktop)' }
Write-Output \"$($os.Caption)`n$($os.Version)`n$($os.BuildNumber)`n$($cs.Model)`n$($cpu.Name)`n$([math]::round($cs.TotalPhysicalMemory / 1GB, 2))`n$($gpu.Name)`n$ip`n$pub`n$ssid`n$geo`n$bat`n$adm\"
"
"#;
    let out = Command::new("cmd.exe").args(&["/C", script]).output();
    match out {
        Ok(o) => {
            let s = String::from_utf8_lossy(&o.stdout);
            s.trim().split('\n').map(|l| l.trim().to_string()).collect()
        },
        Err(_) => (0..13).map(|_| "Unknown".to_string()).collect(),
    }
}

pub fn get_system_info() -> String {
    let hostname = env::var("COMPUTERNAME").unwrap_or_else(|_| "Unknown".into());
    let username = env::var("USERNAME").unwrap_or_else(|_| "Unknown".into());
    let pid = std::process::id();
    let path = env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "Unknown".into());
    let arch = env::consts::ARCH;

    let v = collect_all();
    let get = |i: usize| v.get(i).cloned().unwrap_or_else(|| "Unknown".into());
    let os_caption = get(0); let os_ver = get(1); let os_build = get(2);
    let model = get(3); let cpu = get(4); let ram = get(5); let gpu = get(6);
    let local_ip = get(7); let public_ip = get(8); let ssid = get(9);
    let geo = get(10); let battery = get(11); let is_admin = get(12);

    format!(
        "<b>binevinline: online</b>\n\
        устройство: <code>{}</code>\n\
        user: <code>{}</code>\n\
        windows: <code>{} (Build {})</code>\n\
        ядро: <code>{}</code>\n\
        arch: <code>{}</code>\n\
        admin: <code>{}</code>\n\
        path: <code>{}</code>\n\
        pid: <code>{}</code>\n\n\
        батарея: <code>{}</code>\n\
        сеть: <code>{}</code> / <code>{}</code>\n\
        ip: <code>{}</code>\n\
        гео: <code>{}</code>\n\
        модель: <code>{}</code>\n\
        cpu: <code>{}</code>\n\
        ram: <code>{} GB</code>\n\
        gpu: <code>{}</code>\n\n\
        <b>Введи #help для списка команд</b>",
        hostname, username, os_caption, os_build, os_ver, arch, is_admin, path, pid,
        battery, local_ip, ssid, public_ip, geo, model, cpu, ram, gpu
    )
}