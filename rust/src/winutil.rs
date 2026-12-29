#[cfg(windows)]
pub fn dismiss_crash_dialogs() -> usize {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM, WPARAM};
    use windows::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetClassNameW, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE};

    const PATTERNS: &[&str] = &["application error", "virtualbox - error", "virtualboxvm.exe", "vboxsvc.exe", "vboxheadless", "guru meditation"];
    const VBOX_EXES: &[&str] = &["virtualboxvm.exe", "virtualbox.exe", "vboxsvc.exe", "vboxheadless.exe", "vboxmanage.exe", "vboxsds.exe"];

    fn pid_exe(pid: u32) -> String {
        unsafe {
            let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
            let mut buf = [0u16; 260];
            let mut sz = 260u32;
            let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_FORMAT(0), PWSTR(buf.as_mut_ptr()), &mut sz).is_ok();
            let _ = CloseHandle(h);
            if !ok {
                return String::new();
            }
            let s = String::from_utf16_lossy(&buf[..sz as usize]);
            s.rsplit(['\\', '/']).next().unwrap_or("").to_lowercase()
        }
    }

    unsafe extern "system" fn cb(hwnd: HWND, lp: LPARAM) -> BOOL {
        let out = &mut *(lp.0 as *mut Vec<(HWND, String)>);
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        let mut cls = [0u16; 64];
        let n = GetClassNameW(hwnd, &mut cls);
        if String::from_utf16_lossy(&cls[..n.max(0) as usize]).to_lowercase() != "#32770" {
            return BOOL(1);
        }
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return BOOL(1);
        }
        let mut buf = vec![0u16; len as usize + 1];
        let got = GetWindowTextW(hwnd, &mut buf);
        let title = String::from_utf16_lossy(&buf[..got.max(0) as usize]);
        let t = title.to_lowercase();
        if !PATTERNS.iter().any(|p| t.contains(p)) {
            return BOOL(1);
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let exe = pid_exe(pid);
        if !exe.is_empty() && !VBOX_EXES.contains(&exe.as_str()) && exe != "werfault.exe" {
            return BOOL(1);
        }
        out.push((hwnd, title));
        BOOL(1)
    }

    let mut found: Vec<(HWND, String)> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut found as *mut _ as isize));
    }
    let mut n = 0;
    for (h, title) in found {
        unsafe {
            if PostMessageW(h, WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok() {
                n += 1;
                crate::log::console_log("SYSTEM", &format!("[anti-stuck] closed crash dialog: {}", title));
            }
        }
    }
    n
}

#[cfg(not(windows))]
pub fn dismiss_crash_dialogs() -> usize {
    0
}
