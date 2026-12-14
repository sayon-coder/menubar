use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    LoadCursorW,
    RegisterClassExW,
    WNDCLASSEXW,
    IDC_ARROW,
};

/// Preserve the existing Win32 class name for existing window registration and lookup behavior.
pub const MAC_DOCK_WND_CLASS: PCWSTR = w!("AutumnMacDockWnd");

pub fn register_mac_dock_class(
    hinst: HINSTANCE,
    wnd_proc: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
) {
    unsafe {
        let mut wc = WNDCLASSEXW::default();
        wc.cbSize = size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(wnd_proc);
        wc.hInstance = hinst;
        wc.hCursor = LoadCursorW(None, IDC_ARROW).unwrap_or_default();
        wc.lpszClassName = MAC_DOCK_WND_CLASS;
        let _ = RegisterClassExW(&wc);

    }
}
