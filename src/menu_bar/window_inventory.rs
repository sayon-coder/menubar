use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::size_of;
use std::path::Path;

use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, PROPERTYKEY, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Threading::{
    OpenProcess,
    QueryFullProcessImageNameW,
    PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::Shell::{IShellItem, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows,
    GetClassNameW,
    GetWindow,
    GetWindowLongW,
    GetWindowRect,
    GetWindowTextLengthW,
    GetWindowTextW,
    GetWindowThreadProcessId,
    IsIconic,
    IsWindow,
    IsWindowVisible,
    GWL_EXSTYLE,
    GW_OWNER,
};
use windows_core::BOOL;

#[derive(Clone, PartialEq)]
pub(super) struct WinEntry {
    hwnd: HWND,
    title: String,
    exe_path: String,
    aumid: String,
    icon_hwnd: HWND,
    is_iconic: bool,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetApplicationUserModelId(
        hprocess: HANDLE,
        application_user_model_id_length: *mut u32,
        application_user_model_id: PWSTR,
    ) -> u32;
}

fn canonical_exe_name(path: &str) -> String {
    Path::new(path.trim())
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn shell_display_name(parsing_path: &str) -> Option<String> {
    if parsing_path.is_empty() {
        return None;
    }
    unsafe {
        let wide = to_wide(parsing_path);
        let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).ok()?;
        let pw = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let s = pw.to_string().ok();
        CoTaskMemFree(Some(pw.0 as *const c_void));
        s.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
    }
}

fn pretty_app_name(exe_path: &str, title: &str, aumid: &str) -> String {
    let exe = canonical_exe_name(exe_path);
    match exe.as_str() {
        "explorer.exe" => return "File Explorer".to_string(),
        "msedge.exe" => return "Microsoft Edge".to_string(),
        "chrome.exe" => return "Google Chrome".to_string(),
        "windowsterminal.exe" | "wt.exe" => return "Terminal".to_string(),
        "systemsettings.exe" => return "Settings".to_string(),
        "winstore.app.exe" => return "Microsoft Store".to_string(),
        "calculatorapp.exe" => return "Calculator".to_string(),
        "mspaint.exe" => return "Paint".to_string(),
        "code.exe" => return "VS Code".to_string(),
        "whatsapp.exe" => return "WhatsApp".to_string(),
        "olk.exe" | "outlook.exe" => return "Outlook".to_string(),
        _ => {}
    }
    let low_exe = exe_path.to_ascii_lowercase();
    if !aumid.is_empty()
        && (exe_path.is_empty()
            || low_exe.starts_with("shell:")
            || low_exe.contains("\\windowsapps\\")
            || exe == "applicationframehost.exe")
    {
        if let Some(disp) = shell_display_name(&format!("shell:AppsFolder\\{}", aumid)) {
            return disp;
        }
    }
    if !exe_path.is_empty() && !low_exe.starts_with("shell:") && exe != "applicationframehost.exe" {
        if let Some(stem) = Path::new(exe_path).file_stem().and_then(|s| s.to_str()) {
            if !stem.is_empty() {
                let mut chars = stem.chars();
                if let Some(c) = chars.next() {
                    return format!("{}{}", c.to_uppercase(), chars.as_str());
                }
            }
        }
    }
    let t = title.trim();
    if t.chars().count() > 26 {
        t.chars().take(24).collect::<String>() + ".."
    } else if !t.is_empty() {
        t.to_string()
    } else {
        "App".to_string()
    }
}

pub(super) fn foreground_app_full_title(win: Option<&WinEntry>) -> String {
    let Some(win) = win else {
        return "Desktop".to_string();
    };
    let app_name = pretty_app_name(&win.exe_path, &win.title, &win.aumid);
    let title = win.title.trim();
    if !title.is_empty() && !title.eq_ignore_ascii_case(&app_name) {
        format!("{} - {}", app_name, title)
    } else {
        app_name
    }
}

fn query_process_exe(pid: u32) -> String {
    if pid == 0 {
        return String::new();
    }
    unsafe {
        let Ok(hproc) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 520];
        let mut sz = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            hproc,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut sz,
        )
        .is_ok();
        let _ = CloseHandle(hproc);
        if ok && sz > 0 {
            String::from_utf16_lossy(&buf[..sz as usize])
        } else {
            String::new()
        }
    }
}

#[link(name = "kernel32")]
extern "system" {
    fn GetApplicationUserModelId(
        hprocess: HANDLE,
        application_user_model_id_length: *mut u32,
        application_user_model_id: PWSTR,
    ) -> u32;
}

fn query_process_aumid(pid: u32) -> String {
    if pid == 0 {
        return String::new();
    }
    unsafe {
        let Ok(hproc) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 260];
        let mut len = buf.len() as u32;
        let rc = GetApplicationUserModelId(hproc, &mut len, PWSTR(buf.as_mut_ptr()));
        let _ = CloseHandle(hproc);
        if rc == 0 && len > 1 {
            let s_len = (len as usize).saturating_sub(1).min(buf.len());
            String::from_utf16_lossy(&buf[..s_len]).trim().to_string()
        } else {
            String::new()
        }
    }
}

fn query_window_aumid(hwnd: HWND) -> String {
    const PKEY_AUMID: PROPERTYKEY = PROPERTYKEY {
        fmtid: windows::core::GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3),
        pid: 5,
    };
    unsafe {
        let Ok(ps) = SHGetPropertyStoreForWindow::<IPropertyStore>(hwnd) else {
            return String::new();
        };
        let Ok(mut pv) = ps.GetValue(&PKEY_AUMID) else {
            return String::new();
        };
        let aumid = if let Ok(pw) = PropVariantToStringAlloc(&pv) {
            let s = pw.to_string().unwrap_or_default().trim().to_string();
            CoTaskMemFree(Some(pw.0 as *const c_void));
            s
        } else {
            String::new()
        };
        let _ = PropVariantClear(&mut pv);
        aumid
    }
}

fn resolve_uwp_child(frame_hwnd: HWND, frame_pid: u32) -> Option<(HWND, u32, String)> {
    struct Ctx {
        frame_pid: u32,
        found: Option<(HWND, u32, String)>,
    }
    unsafe extern "system" fn child_cb(hwnd: HWND, lp: LPARAM) -> BOOL {
        let ctx = &mut *(lp.0 as *mut Ctx);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid != 0 && pid != ctx.frame_pid {
            let exe = query_process_exe(pid);
            if !exe.is_empty() {
                ctx.found = Some((hwnd, pid, exe));
                return BOOL(0);
            }
        }
        BOOL(1)
    }
    let mut ctx = Ctx {
        frame_pid,
        found: None,
    };
    unsafe {
        let _ = EnumChildWindows(
            Some(frame_hwnd),
            Some(child_cb),
            LPARAM((&mut ctx as *mut Ctx) as isize),
        );
    }
    ctx.found
}

pub(super) fn collect_foreground_window(
    hwnd: HWND,
    proc_cache: &mut HashMap<u32, (String, String)>,
    hwnd_aumid_cache: &mut HashMap<isize, String>,
) -> Option<WinEntry> {
    if hwnd.0.is_null() || !unsafe { IsWindow(Some(hwnd)).as_bool() }
        || !unsafe { IsWindowVisible(hwnd).as_bool() }
    {
        return None;
    }
    if proc_cache.len() > 128 {
        proc_cache.clear();
    }
    if hwnd_aumid_cache.len() > 256 {
        hwnd_aumid_cache.clear();
    }

    unsafe {
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        const WS_EX_TOOLWINDOW_FLAG: u32 = 0x0000_0080;
        const WS_EX_APPWINDOW_FLAG: u32 = 0x0004_0000;
        const WS_EX_NOACTIVATE_FLAG: u32 = 0x0800_0000;
        if (ex & WS_EX_TOOLWINDOW_FLAG) != 0 {
            return None;
        }
        if (ex & WS_EX_NOACTIVATE_FLAG) != 0 && (ex & WS_EX_APPWINDOW_FLAG) == 0 {
            return None;
        }
        let owner = GetWindow(hwnd, GW_OWNER).unwrap_or_default();
        if !owner.0.is_null() && (ex & WS_EX_APPWINDOW_FLAG) == 0 {
            return None;
        }
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut c_void,
            size_of::<u32>() as u32,
        )
        .is_ok()
            && cloaked != 0
        {
            return None;
        }
        if !IsIconic(hwnd).as_bool() {
            let mut rc = RECT::default();
            if GetWindowRect(hwnd, &mut rc).is_err()
                || (rc.right - rc.left) <= 2
                || (rc.bottom - rc.top) <= 2
            {
                return None;
            }
        }

        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 || pid == std::process::id() {
            return None;
        }

        let mut cls_buf = [0u16; 96];
        let cls_len = GetClassNameW(hwnd, &mut cls_buf);
        let cls = if cls_len > 0 {
            String::from_utf16_lossy(&cls_buf[..cls_len as usize])
        } else {
            String::new()
        };
        if matches!(
            cls.as_str(),
            "Progman"
                | "WorkerW"
                | "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "Windows.UI.Core.CoreWindow"
                | "ApplicationManager_DesktopShellWindow"
                | "ForegroundStaging"
        ) {
            return None;
        }

        let title_len = GetWindowTextLengthW(hwnd);
        if title_len <= 0 {
            return None;
        }
        let mut title_buf = vec![0u16; (title_len as usize).saturating_add(2)];
        let got = GetWindowTextW(hwnd, &mut title_buf);
        let title = if got > 0 {
            String::from_utf16_lossy(&title_buf[..got as usize]).trim().to_string()
        } else {
            String::new()
        };
        if title.is_empty() {
            return None;
        }

        let (mut exe_path, mut aumid) = if let Some((cached_exe, cached_aumid)) = proc_cache.get(&pid) {
            (cached_exe.clone(), cached_aumid.clone())
        } else {
            let exe = query_process_exe(pid);
            let app_id = query_process_aumid(pid);
            if !exe.is_empty() || !app_id.is_empty() {
                proc_cache.insert(pid, (exe.clone(), app_id.clone()));
            }
            (exe, app_id)
        };

        let hwnd_raw = hwnd.0 as isize;
        let mut icon_hwnd = hwnd;
        if canonical_exe_name(&exe_path) == "applicationframehost.exe" {
            let window_aumid = if let Some(cached) = hwnd_aumid_cache.get(&hwnd_raw) {
                cached.clone()
            } else {
                let value = query_window_aumid(hwnd);
                hwnd_aumid_cache.insert(hwnd_raw, value.clone());
                value
            };
            if !window_aumid.is_empty() {
                aumid = window_aumid;
            }
            if let Some((child_hwnd, child_pid, child_exe)) = resolve_uwp_child(hwnd, pid) {
                exe_path = child_exe;
                icon_hwnd = child_hwnd;
                if aumid.is_empty() {
                    aumid = query_process_aumid(child_pid);
                }
            } else if !aumid.is_empty() {
                exe_path = format!("shell:AppsFolder\\{}", aumid);
            } else if title.eq_ignore_ascii_case("settings") {
                exe_path = r"C:\Windows\ImmersiveControlPanel\SystemSettings.exe".to_string();
                aumid = "windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel".to_string();
            } else {
                exe_path.clear();
            }
        } else if aumid.is_empty() {
            aumid = if let Some(cached) = hwnd_aumid_cache.get(&hwnd_raw) {
                cached.clone()
            } else {
                let value = query_window_aumid(hwnd);
                hwnd_aumid_cache.insert(hwnd_raw, value.clone());
                value
            };
        }
        if canonical_exe_name(&exe_path) == "textinputhost.exe" {
            return None;
        }

        Some(WinEntry {
            hwnd,
            title,
            exe_path,
            aumid,
            icon_hwnd,
            is_iconic: IsIconic(hwnd).as_bool(),
        })
    }
}
