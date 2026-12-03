use serde::Serialize;
use std::collections::HashMap;
use std::mem::size_of;
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_NO_MORE_FILES, FILETIME, GetLastError, HWND, INVALID_HANDLE_VALUE, LPARAM,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
};

#[derive(Clone, Debug, Serialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub creation_ts_ms: Option<u64>,
    pub executable_name: String,
    pub executable_path: Option<String>,
    pub parent_pid: Option<u32>,
    pub window_title: Option<String>,
    pub is_foreground: bool,
    pub access_error: Option<u32>,
    pub path_error: Option<u32>,
    pub identity_error: Option<u32>,
    pub discovered_ts_ms: u64,
}

fn wide_string(chars: &[u16]) -> String {
    String::from_utf16_lossy(&chars[..chars.iter().position(|c| *c == 0).unwrap_or(chars.len())])
}

fn filetime_ms(time: FILETIME) -> u64 {
    let ticks = (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
    ticks.saturating_sub(116_444_736_000_000_000) / 10_000
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

unsafe extern "system" fn window_callback(window: HWND, context: LPARAM) -> i32 {
    // SAFETY: EnumWindows invokes this callback synchronously while the map remains alive.
    if unsafe { IsWindowVisible(window) } == 0 {
        return 1;
    }
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(window, &mut pid);
    }
    let mut title = [0u16; 256];
    let length = unsafe { GetWindowTextW(window, title.as_mut_ptr(), title.len() as i32) };
    if length > 0 {
        let windows = unsafe { &mut *(context as *mut HashMap<u32, String>) };
        windows
            .entry(pid)
            .or_insert_with(|| String::from_utf16_lossy(&title[..length as usize]));
    }
    1
}

pub fn list_processes() -> Result<Vec<ProcessInfo>, String> {
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return Err(format!(
            "Process snapshot failed, Windows error {}",
            unsafe { GetLastError() }
        ));
    }
    let mut windows: HashMap<u32, String> = HashMap::new();
    unsafe {
        EnumWindows(Some(window_callback), &mut windows as *mut _ as LPARAM);
    }
    let foreground = unsafe { GetForegroundWindow() };
    let mut foreground_pid = 0;
    unsafe {
        GetWindowThreadProcessId(foreground, &mut foreground_pid);
    }
    let discovered_ts_ms = now_ms();
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..unsafe { std::mem::zeroed() }
    };
    let mut results = Vec::new();
    let mut has_entry = unsafe { Process32FirstW(snapshot, &mut entry) } != 0;
    if !has_entry {
        let error = unsafe { GetLastError() };
        unsafe {
            CloseHandle(snapshot);
        }
        return if error == ERROR_NO_MORE_FILES {
            Ok(results)
        } else {
            Err(format!(
                "Process snapshot enumeration failed, Windows error {error}"
            ))
        };
    }
    while has_entry {
        let pid = entry.th32ProcessID;
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        let mut process = ProcessInfo {
            pid,
            creation_ts_ms: None,
            executable_name: wide_string(&entry.szExeFile),
            executable_path: None,
            parent_pid: (entry.th32ParentProcessID != 0).then_some(entry.th32ParentProcessID),
            window_title: windows.remove(&pid),
            is_foreground: pid == foreground_pid,
            access_error: None,
            path_error: None,
            identity_error: None,
            discovered_ts_ms,
        };
        if handle.is_null() {
            process.access_error = Some(unsafe { GetLastError() });
        } else {
            let mut created = FILETIME::default();
            let mut exited = FILETIME::default();
            let mut kernel = FILETIME::default();
            let mut user = FILETIME::default();
            if unsafe { GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user) }
                != 0
            {
                process.creation_ts_ms = Some(filetime_ms(created));
            } else {
                process.identity_error = Some(unsafe { GetLastError() });
            }
            let mut path = [0u16; 32768];
            let mut length = path.len() as u32;
            if unsafe { QueryFullProcessImageNameW(handle, 0, path.as_mut_ptr(), &mut length) } != 0
            {
                process.executable_path = Some(String::from_utf16_lossy(&path[..length as usize]));
            } else {
                process.path_error = Some(unsafe { GetLastError() });
            }
            unsafe {
                CloseHandle(handle);
            }
        }
        results.push(process);
        has_entry = unsafe { Process32NextW(snapshot, &mut entry) } != 0;
    }
    unsafe {
        CloseHandle(snapshot);
    }
    Ok(results)
}

pub fn validate_identity(pid: u32, creation_ts_ms: u64) -> Result<ProcessInfo, String> {
    if pid == 0 || creation_ts_ms == 0 {
        return Err("PID and creation time are required".into());
    }
    let process = list_processes()?
        .into_iter()
        .find(|p| p.pid == pid)
        .ok_or("Process has exited")?;
    if process.creation_ts_ms != Some(creation_ts_ms) {
        return Err("Process identity changed or cannot be verified".into());
    }
    Ok(process)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn current_process_identity_is_stable_and_stale_identity_fails() {
        let pid = std::process::id();
        let process = list_processes()
            .unwrap()
            .into_iter()
            .find(|p| p.pid == pid)
            .unwrap();
        let creation = process.creation_ts_ms.unwrap();
        assert_eq!(
            validate_identity(pid, creation).unwrap().creation_ts_ms,
            Some(creation)
        );
        assert!(validate_identity(pid, creation + 1).is_err());
        assert!(validate_identity(u32::MAX, creation).is_err());
    }
}
