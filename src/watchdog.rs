#![windows_subsystem = "windows"]
mod legacy_restore;
use std::fs;
use std::path::Path;
use std::time::Duration;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{OpenEventW, OpenProcess, WaitForSingleObject, EVENT_ALL_ACCESS, INFINITE, PROCESS_SYNCHRONIZE};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, IsWindowVisible};
use legacy_restore::{exe_dir, is_portable_mode, status_snapshot_path, to_wide};

fn main() {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let mut watch_pid: Option<u32> = None;
    let mut cli_portable = false;
    let mut args = raw_args.into_iter();
    while let Some(a) = args.next() {
        if a.eq_ignore_ascii_case("--portable") {
            cli_portable = true;
        } else if a.eq_ignore_ascii_case("--watch") || a.eq_ignore_ascii_case("--watchdog") {
            if let Some(pid_s) = args.next() {
                if let Ok(pid) = pid_s.parse::<u32>() {
                    watch_pid = Some(pid);
                }
            }
        }
    }

    let Some(ppid) = watch_pid.filter(|&p| p != 0) else {
        return;
    };

    let ev_name = format!("Local\\AutumnDeckCleanExit_{}", ppid);
    let ev_w = to_wide(&ev_name);
    unsafe {
        let h_clean = OpenEventW(EVENT_ALL_ACCESS, false, PCWSTR(ev_w.as_ptr())).unwrap_or_default();
        if let Ok(h_proc) = OpenProcess(PROCESS_SYNCHRONIZE, false, ppid) {
            if !h_proc.0.is_null() {
                let _ = WaitForSingleObject(h_proc, INFINITE);
                let _ = CloseHandle(h_proc);
            } else {
                if !h_clean.0.is_null() {
                    let _ = CloseHandle(h_clean);
                }
                return;
            }
        } else {
            if !h_clean.0.is_null() {
                let _ = CloseHandle(h_clean);
            }
            return;
        }

        std::thread::sleep(Duration::from_millis(45));
        let clean = !h_clean.0.is_null() && WaitForSingleObject(h_clean, 0) == WAIT_OBJECT_0;
        if !h_clean.0.is_null() {
            let _ = CloseHandle(h_clean);
        }
        if !clean {
            let mut need_explorer = legacy_restore::emergency_restore_surface();
            legacy_restore::emergency_restore_taskbar_and_workarea();
            if let Ok(hw) = FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) {
                if !hw.0.is_null() && !IsWindowVisible(hw).as_bool() {
                    need_explorer = true;
                }
            }
            let mut restarted = false;
            if need_explorer {
                // Delegate to the current AutumnBar executable first; retain the legacy path
                // for older AutumnDeck installations that have not been upgraded in place.
                let current_main = exe_dir().join("AutumnBar.exe");
                let legacy_main = exe_dir().join("AutumnDeck.exe");
                let main_exe = if Path::new(&current_main).is_file() {
                    current_main
                } else {
                    legacy_main
                };
                if Path::new(&main_exe).is_file() {
                    let ok = std::process::Command::new(&main_exe)
                        .arg("--restore")
                        .status()
                        .map(|s| s.success())
                        .unwrap_or(false);
                    restarted = ok;
                    if !ok {
                        legacy_restore::restart_explorer_cleanly();
                        restarted = true;
                    }
                } else {
                    legacy_restore::restart_explorer_cleanly();
                    restarted = true;
                }
            }
            let path = status_snapshot_path(is_portable_mode(cli_portable));
            let _ = fs::write(
                path,
                format!(
                    "tag=WATCHDOG_RESTORE ppid={} watchdog_pid={} explorer_restarted={}\r\n",
                    ppid,
                    std::process::id(),
                    restarted
                ),
            );
        }
    }
}
