//! Minimal Win32 shell launcher used by AutumnBar's menu-bar actions.

use windows::core::{w, PCWSTR};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Launches a regular file/URI shortcut or a `shell:AppsFolder\\<AUMID>` modern app.
pub(crate) fn launch_app_path(app_path: &str) {
    let trimmed = app_path.trim();
    if trimmed.is_empty() {
        return;
    }

    unsafe {
        if trimmed.to_ascii_lowercase().starts_with("shell:") {
            let argument = to_wide(trimmed);
            let _ = ShellExecuteW(
                None,
                w!("open"),
                w!("explorer.exe"),
                PCWSTR(argument.as_ptr()),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
        } else {
            let path = to_wide(trimmed);
            let _ = ShellExecuteW(
                None,
                w!("open"),
                PCWSTR(path.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
        }
    }
}
