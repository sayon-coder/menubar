use crate::config::{to_wide, AppConfig};
use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow,
    AppendMenuW,
    AttachThreadInput,
    CheckMenuItem,
    GetForegroundWindow,
    GetWindowThreadProcessId,
    IsWindow,
    SetForegroundWindow,
    HMENU,
    MF_BYCOMMAND,
    MF_CHECKED,
    MF_STRING,
    MF_UNCHECKED,
    ASFW_ANY,
    SW_SHOWNORMAL,
};

pub(super) const IDM_DOCK_SETTINGS: usize = 4113;
pub(super) const IDM_DOCK_TASKMGR: usize = 4116;
pub(super) const IDM_DOCK_SHOW_DESKTOP: usize = 4117;
pub(super) const IDM_DOCK_EXPLORER: usize = 4118;
pub(super) const IDM_CLEAN_TOPBAR_TOGGLE: usize = 4170;
pub(super) const IDM_CLEAN_TOPBAR_TOP: usize = 4171;
pub(super) const IDM_CLEAN_TOPBAR_BOT: usize = 4172;
pub(super) const IDM_CLEAN_TOPBAR_AUTO: usize = 4173;
pub(super) const IDM_CLEAN_TOPBAR_FULL: usize = 4174;
pub(super) const IDM_CLEAN_TOPBAR_FLOAT: usize = 4175;
pub(super) const IDM_CLEAN_TOPBAR_DESK_ONLY: usize = 4176;
pub(super) const IDM_CLEAN_TOPBAR_STACKED: usize = 4177;
pub(super) const IDM_WINX_APPS: usize = 4140;
pub(super) const IDM_WINX_POWER: usize = 4141;
pub(super) const IDM_WINX_EVENTVWR: usize = 4142;
pub(super) const IDM_WINX_SYSTEM: usize = 4143;
pub(super) const IDM_WINX_DEVMGMT: usize = 4144;
pub(super) const IDM_WINX_NETWORK: usize = 4145;
pub(super) const IDM_WINX_DISKMGMT: usize = 4146;
pub(super) const IDM_WINX_COMPMGMT: usize = 4147;
pub(super) const IDM_WINX_TERMINAL: usize = 4148;
pub(super) const IDM_WINX_TERMINAL_ADMIN: usize = 4149;
pub(super) const IDM_WINX_SETTINGS: usize = 4150;
pub(super) const IDM_WINX_SEARCH: usize = 4151;
pub(super) const IDM_WINX_RUN: usize = 4152;
pub(super) const IDM_WINX_LOCK: usize = 4153;

pub(super) unsafe fn force_foreground_for_menu(hwnd: HWND) -> HWND {
    let prev_fg = GetForegroundWindow();
    let _ = AllowSetForegroundWindow(ASFW_ANY);
    if !SetForegroundWindow(hwnd).as_bool() && !prev_fg.0.is_null() {
        let fg_tid = GetWindowThreadProcessId(prev_fg, None);
        let cur_tid = GetCurrentThreadId();
        if fg_tid != 0 && cur_tid != 0 && fg_tid != cur_tid {
            let _ = AttachThreadInput(cur_tid, fg_tid, true);
            let _ = SetForegroundWindow(hwnd);
            let _ = AttachThreadInput(cur_tid, fg_tid, false);
        }
    }
    prev_fg
}

pub(super) unsafe fn restore_prev_fg(dock_hwnd: HWND, prev_fg: HWND) {
    if !prev_fg.0.is_null() && prev_fg != dock_hwnd && IsWindow(Some(prev_fg)).as_bool() {
        let fg_tid = GetWindowThreadProcessId(prev_fg, None);
        let cur_tid = GetCurrentThreadId();
        if fg_tid != 0 && cur_tid != 0 && fg_tid != cur_tid {
            let _ = AttachThreadInput(cur_tid, fg_tid, true);
            let _ = SetForegroundWindow(prev_fg);
            let _ = AttachThreadInput(cur_tid, fg_tid, false);
        } else {
            let _ = SetForegroundWindow(prev_fg);
        }
    }
}

pub(super) unsafe fn run_as_admin(target: &str) {
    let verb = to_wide("runas");
    let file = to_wide(target);
    let _ = ShellExecuteW(
        None,
        PCWSTR(verb.as_ptr()),
        PCWSTR(file.as_ptr()),
        PCWSTR::null(),
        PCWSTR::null(),
        SW_SHOWNORMAL,
    );
}

pub(super) unsafe fn add_menu_item(hmenu: HMENU, id: usize, label: &str) {
    let w = to_wide(label);
    let _ = AppendMenuW(hmenu, MF_STRING, id, PCWSTR(w.as_ptr()));
}

pub(super) unsafe fn add_checked_item(hmenu: HMENU, id: usize, label: &str, checked: bool) {
    add_menu_item(hmenu, id, label);
    let _ = CheckMenuItem(
        hmenu,
        id as u32,
        MF_BYCOMMAND.0 | if checked { MF_CHECKED.0 } else { MF_UNCHECKED.0 },
    );
}

pub(super) unsafe fn append_clean_top_bar_quick_toggle(parent: HMENU, cfg: &AppConfig) {
    if !cfg.mac_dock_enabled {
        return;
    }
    add_menu_item(
        parent,
        IDM_CLEAN_TOPBAR_TOGGLE,
        if cfg.clean_top_bar_enabled {
            "Hide Top Bar (Dock Only)"
        } else {
            "Show Top Bar"
        },
    );
}
