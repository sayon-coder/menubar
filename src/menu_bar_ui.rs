//! Menu Bar Edition settings window.
//! Native Win32 controls, live-applied to the shared AppConfig.

use std::mem::size_of;
use std::sync::Once;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::Graphics::Gdi::{
    CreateSolidBrush, DeleteObject, FillRect, GetStockObject, SetBkColor, SetBkMode, SetTextColor,
    HBRUSH, HDC, HGDIOBJ, DEFAULT_GUI_FONT, TRANSPARENT,
};
use windows::Win32::UI::Controls::Dialogs::{
    ChooseColorW, CHOOSECOLORW, CC_FULLOPEN, CC_RGBINIT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, GetClientRect, GetDlgItem, GetWindowTextW, IsWindowVisible,
    LoadCursorW, RegisterClassExW, SendMessageW, SetForegroundWindow, SetWindowPos,
    SetWindowTextW, ShowWindow,
    CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, HMENU, IDC_ARROW, SW_HIDE,
    SW_SHOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WM_CLOSE, WM_COMMAND, WM_CTLCOLORSTATIC,
    WM_DESTROY, WM_ERASEBKGND, WM_SETFONT,
    WNDCLASSEXW, WS_CAPTION, WS_CHILD, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
};

use crate::config::{
    AppConfig, CleanTopBarEdge, CleanTopBarStyle, TaskbarTheme,
};

pub const MENU_BAR_UI_CLASS: PCWSTR = w!("AutumnMenuBarSettingsWnd");
static REGISTER_ONCE: Once = Once::new();

const C_BG: u32 = 0x00201A18;
const C_TEXT: u32 = 0x00F2EDE8;

const ID_STYLE: i32 = 1001;
const ID_THEME: i32 = 1002;
const ID_EDGE: i32 = 1003;
const ID_HEIGHT: i32 = 1010;
const ID_OPACITY: i32 = 1011;
const ID_APPLY_NUM: i32 = 1012;
const ID_BG_COLOR: i32 = 1020;
const ID_TEXT_COLOR: i32 = 1021;
const ID_RESET_COLORS: i32 = 1022;
const ID_ITEM_BASE: i32 = 1100;
const ID_BEHAV_BASE: i32 = 1200;
const ID_QS_BASE: i32 = 1300;
const ID_STARTUP: i32 = 1400;
const ID_START_MIN: i32 = 1401;
const ID_OPEN_CONFIG: i32 = 1402;
const ID_RESET_ALL: i32 = 1403;
const ID_QUIT: i32 = 1404;

const ST_GROUP: u32 = 0x0007;
const ST_CHECK: u32 = 0x0003;
const BM_GETCHECK: u32 = 0x00F0;
const BM_SETCHECK: u32 = 0x00F1;
const CB_ADDSTRING: u32 = 0x0143;
const CB_SETCURSEL: u32 = 0x014E;
const CB_GETCURSEL: u32 = 0x0147;
const BST_ON: usize = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuBarUiCommand {
    None,
    Changed,
    StartupChanged(bool),
    ResetAll,
    OpenConfig,
    Quit,
}

pub struct MenuBarUi {
    hwnd: HWND,
    hinst: HINSTANCE,
    brush: HBRUSH,
    syncing: bool,
}

impl Default for MenuBarUi {
    fn default() -> Self {
        Self {
            hwnd: HWND::default(),
            hinst: HINSTANCE::default(),
            brush: HBRUSH::default(),
            syncing: false,
        }
    }
}

impl MenuBarUi {
    pub fn new(hinst: HINSTANCE) -> Self {
        Self { hinst, ..Self::default() }
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    pub fn is_visible(&self) -> bool {
        !self.hwnd.0.is_null() && unsafe { IsWindowVisible(self.hwnd).as_bool() }
    }

    pub fn open(&mut self, cfg: &AppConfig) {
        unsafe {
            if self.hwnd.0.is_null() {
                self.brush = CreateSolidBrush(COLORREF(C_BG));
                let h = CreateWindowExW(
                    Default::default(),
                    MENU_BAR_UI_CLASS,
                    w!("AutumnBar - Menu Bar Settings"),
                    WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
                    CW_USEDEFAULT,
                    CW_USEDEFAULT,
                    880,
                    720,
                    None,
                    None,
                    Some(self.hinst),
                    None,
                )
                .expect("menu bar settings window");
                self.hwnd = h;
                let yes: i32 = 1;
                let _ = DwmSetWindowAttribute(
                    h,
                    DWMWA_USE_IMMERSIVE_DARK_MODE,
                    &yes as *const i32 as *const _,
                    size_of::<i32>() as u32,
                );
                self.build_controls(cfg);
            }
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            let _ = SetWindowPos(
                self.hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            let _ = SetForegroundWindow(self.hwnd);
        }
    }

    pub fn sync_from_config(&mut self, cfg: &AppConfig) {
        if self.hwnd.0.is_null() || !self.is_visible() {
            return;
        }
        self.syncing = true;
        self.load_values(cfg);
        self.syncing = false;
    }

    fn ctl(&self, class: PCWSTR, text: PCWSTR, style: u32, id: i32, r: (i32, i32, i32, i32)) -> HWND {
        unsafe {
            let h = CreateWindowExW(
                Default::default(),
                class,
                text,
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(style),
                r.0, r.1, r.2, r.3,
                Some(self.hwnd),
                Some(HMENU(id as isize as *mut core::ffi::c_void)),
                Some(self.hinst),
                None,
            )
            .unwrap_or_default();
            let f = GetStockObject(DEFAULT_GUI_FONT);
            let _ = SendMessageW(h, WM_SETFONT, Some(WPARAM(f.0 as usize)), Some(LPARAM(1)));
            h
        }
    }

    fn label(&self, text: &str, x: i32, y: i32, w: i32) -> HWND {
        let t = crate::config::to_wide(text);
        self.ctl(w!("STATIC"), PCWSTR(t.as_ptr()), 0, 0, (x, y, w, 20))
    }

    fn group(&self, text: &str, x: i32, y: i32, w: i32, h: i32) {
        let t = crate::config::to_wide(text);
        self.ctl(w!("BUTTON"), PCWSTR(t.as_ptr()), ST_GROUP, 0, (x, y, w, h));
    }

    fn check(&self, text: &str, id: i32, on: bool, x: i32, y: i32, w: i32) -> HWND {
        let t = crate::config::to_wide(text);
        let h = self.ctl(w!("BUTTON"), PCWSTR(t.as_ptr()), ST_CHECK, id, (x, y, w, 24));
        unsafe { SendMessageW(h, BM_SETCHECK, Some(WPARAM(if on { BST_ON } else { 0 })), Some(LPARAM(0))); }
        h
    }

    fn combo(&self, id: i32, items: &[String], sel: usize, x: i32, y: i32, w: i32) -> HWND {        let h = self.ctl(w!("COMBOBOX"), PCWSTR::null(), 3, id, (x, y, w, 220));
        for s in items {
            let t = crate::config::to_wide(s);
            unsafe { SendMessageW(h, CB_ADDSTRING, Some(WPARAM(0)), Some(LPARAM(t.as_ptr() as isize))); }
        }
        unsafe { SendMessageW(h, CB_SETCURSEL, Some(WPARAM(sel)), Some(LPARAM(0))); }
        h
    }

    fn build_controls(&mut self, cfg: &AppConfig) {
        self.build_appearance(cfg);
        self.build_items(cfg);
        self.build_behavior(cfg);
        self.build_quick(cfg);
        self.build_system(cfg);
        self.load_values(cfg);
    }

    fn build_appearance(&mut self, cfg: &AppConfig) {
        self.group("Appearance", 16, 8, 420, 300);
        self.label("Style", 30, 38, 90);
        self.label("Theme", 30, 78, 90);
        self.label("Position", 30, 118, 90);
        self.label("Height (px)", 30, 158, 90);
        self.label("Opacity (%)", 30, 192, 90);
        let styles: Vec<String> = ["Auto (match theme)", "Full-width macOS bar", "Floating glass pill", "Split islands"]
            .iter().map(|s| s.to_string()).collect();
        let style_sel = match cfg.clean_top_bar_style {
            CleanTopBarStyle::Auto => 0,
            CleanTopBarStyle::FullWidth => 1,
            CleanTopBarStyle::Floating => 2,
            CleanTopBarStyle::SplitIslands => 3,
        };
        self.combo(ID_STYLE, &styles, style_sel, 130, 34, 280);
        let themes: Vec<String> = TaskbarTheme::ALL.iter().map(|t| t.label().to_string()).collect();
        let theme_sel = TaskbarTheme::ALL.iter().position(|t| *t == cfg.tb_theme).unwrap_or(0);
        self.combo(ID_THEME, &themes, theme_sel, 130, 74, 280);
        let edges: Vec<String> = ["Top of screen", "Bottom of screen", "Below bottom dock"]
            .iter().map(|s| s.to_string()).collect();
        let edge_sel = match cfg.clean_top_bar_edge {
            CleanTopBarEdge::Top => 0,
            CleanTopBarEdge::Bottom => 1,
            CleanTopBarEdge::BottomStacked => 2,
        };
        self.combo(ID_EDGE, &edges, edge_sel, 130, 114, 280);
        let h = crate::config::to_wide(&cfg.top_bar_height_px.to_string());
        self.ctl(w!("EDIT"), PCWSTR(h.as_ptr()), 0x00802000, ID_HEIGHT, (130, 154, 74, 24));
        let o = crate::config::to_wide(&cfg.top_bar_opacity_pct.to_string());
        self.ctl(w!("EDIT"), PCWSTR(o.as_ptr()), 0x00802000, ID_OPACITY, (130, 188, 74, 24));
        let t = crate::config::to_wide("Apply");
        self.ctl(w!("BUTTON"), PCWSTR(t.as_ptr()), 0, ID_APPLY_NUM, (230, 150, 90, 30));
        let t = crate::config::to_wide("Background color...");
        self.ctl(w!("BUTTON"), PCWSTR(t.as_ptr()), 0, ID_BG_COLOR, (30, 232, 180, 30));
        let t = crate::config::to_wide("Text color...");
        self.ctl(w!("BUTTON"), PCWSTR(t.as_ptr()), 0, ID_TEXT_COLOR, (222, 232, 150, 30));
        let t = crate::config::to_wide("Reset colors");
        self.ctl(w!("BUTTON"), PCWSTR(t.as_ptr()), 0, ID_RESET_COLORS, (30, 266, 150, 28));
    }
    fn build_items(&mut self, cfg: &AppConfig) {
        self.group("Menu Bar Items", 456, 8, 390, 300);
        let rows = [
            ("Show application menu", cfg.top_bar_show_app_menu),
            ("Show Control Center", cfg.top_bar_show_cc),
            ("Show hidden tray icons (^)", cfg.top_bar_show_hidden),
            ("Show sound", cfg.top_bar_show_sound),
            ("Show Wi-Fi", cfg.top_bar_show_wifi),
            ("Show battery", cfg.top_bar_show_battery),
            ("Show search", cfg.top_bar_show_search),
            ("Show clock", cfg.top_bar_show_clock),
            ("Use native Windows Quick Settings", cfg.dock_tray_native_quick_settings),
        ];
        for (i, (text, on)) in rows.iter().enumerate() {
            self.check(text, ID_ITEM_BASE + i as i32, *on, 470, 38 + (i as i32) * 26, 360);
        }
    }
    fn build_behavior(&mut self, cfg: &AppConfig) {
        self.group("Behaviour", 16, 316, 420, 190);
        let rows = [
            ("Hide when an app is focused (Desktop only)", cfg.clean_top_bar_desktop_only),
            ("Hide in fullscreen games", cfg.game_mode_pause),
            ("Show on secondary monitors", cfg.secondary_display_enabled),
            ("Clock: 24-hour time", cfg.w_clock.use_24h.unwrap_or(cfg.widgets_24h)),
            ("Clock: show seconds", cfg.w_clock.show_seconds),
            ("Clock: show date", cfg.w_clock.show_date),
            ("Tint glass from desktop wallpaper", cfg.tb_match_wallpaper),
        ];
        for (i, (text, on)) in rows.iter().enumerate() {
            self.check(text, ID_BEHAV_BASE + i as i32, *on, 30, 346 + (i as i32) * 24, 390);
        }
    }
    fn build_quick(&mut self, cfg: &AppConfig) {
        self.group("Quick Settings Sections", 456, 316, 390, 240);
        let rows = [
            ("Connectivity", cfg.qs_show_connectivity),
            ("Toggles", cfg.qs_show_toggles),
            ("Actions", cfg.qs_show_actions),
            ("Now playing", cfg.qs_show_media),
            ("Brightness", cfg.qs_show_brightness),
            ("Volume", cfg.qs_show_volume),
            ("Battery", cfg.qs_show_battery),
            ("Audio output", cfg.qs_show_audio_out),
            ("Settings button", cfg.qs_show_settings_btn),
        ];
        for (i, (text, on)) in rows.iter().enumerate() {
            self.check(text, ID_QS_BASE + i as i32, *on, 470, 346 + (i as i32) * 23, 360);
        }
    }
    fn build_system(&mut self, cfg: &AppConfig) {
        self.group("System", 16, 560, 830, 110);
        self.check("Start with Windows", ID_STARTUP, crate::config::is_startup_enabled(), 30, 586, 200);
        self.check("Start minimized", ID_START_MIN, cfg.start_minimized, 260, 586, 200);
        let items: [(i32, &str); 3] = [
            (ID_OPEN_CONFIG, "Open config folder"),
            (ID_RESET_ALL, "Reset bar settings"),
            (ID_QUIT, "Quit AutumnBar"),
        ];
        for (i, (id, text)) in items.iter().enumerate() {
            let t = crate::config::to_wide(text);
            self.ctl(w!("BUTTON"), PCWSTR(t.as_ptr()), 0, *id, (30 + (i as i32) * 170, 620, 160, 30));
        }
        self.label("Changes apply live.", 480, 626, 350);
    }
    fn set_check(&self, id: i32, on: bool) {
        unsafe {
            let h = GetDlgItem(Some(self.hwnd), id).unwrap_or_default();
            if !h.0.is_null() {
                SendMessageW(h, BM_SETCHECK, Some(WPARAM(if on { BST_ON } else { 0 })), Some(LPARAM(0)));
            }
        }
    }

    fn set_combo(&self, id: i32, sel: usize) {
        unsafe {
            let h = GetDlgItem(Some(self.hwnd), id).unwrap_or_default();
            if !h.0.is_null() {
                SendMessageW(h, CB_SETCURSEL, Some(WPARAM(sel)), Some(LPARAM(0)));
            }
        }
    }

    fn set_text(&self, id: i32, s: &str) {
        let t = crate::config::to_wide(s);
        unsafe { let _ = SetWindowTextW(GetDlgItem(Some(self.hwnd), id).unwrap_or_default(), PCWSTR(t.as_ptr())); }
    }

    fn read_check(&self, id: i32) -> bool {
        unsafe {
            let h = GetDlgItem(Some(self.hwnd), id).unwrap_or_default();
            !h.0.is_null() && SendMessageW(h, BM_GETCHECK, Some(WPARAM(0)), Some(LPARAM(0))).0 != 0
        }
    }

    fn read_combo(&self, id: i32) -> usize {
        unsafe {
            let h = GetDlgItem(Some(self.hwnd), id).unwrap_or_default();
            if h.0.is_null() { 0 } else { SendMessageW(h, CB_GETCURSEL, Some(WPARAM(0)), Some(LPARAM(0))).0 as usize }
        }
    }

    fn read_text(&self, id: i32) -> String {
        let mut buf = [0u16; 32];
        unsafe {
            let h = GetDlgItem(Some(self.hwnd), id).unwrap_or_default();
            if h.0.is_null() { return String::new(); }
            let n = GetWindowTextW(h, &mut buf).min(31) as usize;
            String::from_utf16_lossy(&buf[..n])
        }
    }

    fn load_values(&mut self, cfg: &AppConfig) {
        let style = match cfg.clean_top_bar_style {
            CleanTopBarStyle::Auto => 0, CleanTopBarStyle::FullWidth => 1,
            CleanTopBarStyle::Floating => 2, CleanTopBarStyle::SplitIslands => 3,
        };
        self.set_combo(ID_STYLE, style);
        self.set_combo(ID_THEME, TaskbarTheme::ALL.iter().position(|t| *t == cfg.tb_theme).unwrap_or(0));
        let edge = match cfg.clean_top_bar_edge {
            CleanTopBarEdge::Top => 0, CleanTopBarEdge::Bottom => 1, CleanTopBarEdge::BottomStacked => 2,
        };
        self.set_combo(ID_EDGE, edge);
        self.set_text(ID_HEIGHT, &cfg.top_bar_height_px.to_string());
        self.set_text(ID_OPACITY, &cfg.top_bar_opacity_pct.to_string());
        let items = [
            cfg.top_bar_show_app_menu, cfg.top_bar_show_cc, cfg.top_bar_show_hidden,
            cfg.top_bar_show_sound, cfg.top_bar_show_wifi, cfg.top_bar_show_battery,
            cfg.top_bar_show_search, cfg.top_bar_show_clock, cfg.dock_tray_native_quick_settings,
        ];
        for (i, on) in items.iter().enumerate() {
            self.set_check(ID_ITEM_BASE + i as i32, *on);
        }
        let beh = [
            cfg.clean_top_bar_desktop_only, cfg.game_mode_pause, cfg.secondary_display_enabled,
            cfg.w_clock.use_24h.unwrap_or(cfg.widgets_24h), cfg.w_clock.show_seconds,
            cfg.w_clock.show_date, cfg.tb_match_wallpaper,
        ];
        for (i, on) in beh.iter().enumerate() {
            self.set_check(ID_BEHAV_BASE + i as i32, *on);
        }
        let qs = [
            cfg.qs_show_connectivity, cfg.qs_show_toggles, cfg.qs_show_actions,
            cfg.qs_show_media, cfg.qs_show_brightness, cfg.qs_show_volume,
            cfg.qs_show_battery, cfg.qs_show_audio_out, cfg.qs_show_settings_btn,
        ];
        for (i, on) in qs.iter().enumerate() {
            self.set_check(ID_QS_BASE + i as i32, *on);
        }
        self.set_check(ID_START_MIN, cfg.start_minimized);
        self.set_check(ID_STARTUP, crate::config::is_startup_enabled());
    }

    pub fn handle_message(
        &mut self, hwnd: HWND, msg: u32, wparam: WPARAM, _lparam: LPARAM, cfg: &mut AppConfig,
    ) -> Option<(LRESULT, MenuBarUiCommand)> {
        if self.hwnd.0.is_null() || hwnd != self.hwnd {
            return None;
        }
        match msg {
            WM_CLOSE => {
                unsafe { let _ = ShowWindow(self.hwnd, SW_HIDE); }
                Some((LRESULT(0), MenuBarUiCommand::None))
            }
            WM_ERASEBKGND => {
                let mut rc = RECT::default();
                unsafe {
                    let _ = GetClientRect(self.hwnd, &mut rc);
                    FillRect(HDC(wparam.0 as *mut core::ffi::c_void), &rc, self.brush);
                }
                Some((LRESULT(1), MenuBarUiCommand::None))
            }
            WM_CTLCOLORSTATIC => {
                let dc = HDC(wparam.0 as *mut core::ffi::c_void);
                unsafe {
                    SetBkMode(dc, TRANSPARENT);
                    SetBkColor(dc, COLORREF(C_BG));
                    SetTextColor(dc, COLORREF(C_TEXT));
                }
                Some((LRESULT(self.brush.0 as isize), MenuBarUiCommand::None))
            }
            WM_COMMAND => {
                if !self.syncing {
                    let id = (wparam.0 & 0xFFFF) as i32;
                    let note = ((wparam.0 >> 16) & 0xFFFF) as u32;
                    let cmd = self.apply_command(id, note, cfg);
                    return Some((LRESULT(0), cmd));
                }
                Some((LRESULT(0), MenuBarUiCommand::None))
            }
            WM_DESTROY => {
                if !self.brush.0.is_null() {
                    unsafe { let _ = DeleteObject(HGDIOBJ(self.brush.0)); }
                    self.brush = HBRUSH::default();
                }
                self.hwnd = HWND::default();
                Some((LRESULT(0), MenuBarUiCommand::None))
            }
            _ => None,
        }
    }

    fn pick_color(&self, cur: Option<u32>) -> Option<u32> {
        let rgb = cur.unwrap_or(0x1D1D1F);
        let init = COLORREF(((rgb & 0xFF) << 16) | (rgb & 0x00FF00) | ((rgb >> 16) & 0xFF));
        let mut cust = [COLORREF(0x00FFFFFF); 16];
        let mut cc = CHOOSECOLORW {
            lStructSize: size_of::<CHOOSECOLORW>() as u32,
            hwndOwner: self.hwnd,
            rgbResult: init,
            lpCustColors: cust.as_mut_ptr(),
            Flags: CC_FULLOPEN | CC_RGBINIT,
            ..Default::default()
        };
        unsafe {
            if !ChooseColorW(&mut cc).as_bool() {
                return None;
            }
        }
        let c = cc.rgbResult.0;
        Some(((c & 0xFF) << 16) | (c & 0x00FF00) | ((c >> 16) & 0xFF))
    }

    fn apply_command(&mut self, id: i32, note: u32, cfg: &mut AppConfig) -> MenuBarUiCommand {
        const CBN_SELCHANGE: u32 = 1;
        if note == CBN_SELCHANGE {
            match id {
                ID_STYLE => {
                    cfg.clean_top_bar_style = match self.read_combo(id) {
                        1 => CleanTopBarStyle::FullWidth,
                        2 => CleanTopBarStyle::Floating,
                        3 => CleanTopBarStyle::SplitIslands,
                        _ => CleanTopBarStyle::Auto,
                    };
                }
                ID_THEME => {
                    let i = self.read_combo(id).min(TaskbarTheme::ALL.len() - 1);
                    cfg.tb_theme = TaskbarTheme::ALL[i];
                }
                ID_EDGE => {
                    cfg.clean_top_bar_edge = match self.read_combo(id) {
                        1 => CleanTopBarEdge::Bottom,
                        2 => CleanTopBarEdge::BottomStacked,
                        _ => CleanTopBarEdge::Top,
                    };
                }
                _ => return MenuBarUiCommand::None,
            }
            return MenuBarUiCommand::Changed;
        }
        if (ID_ITEM_BASE..ID_ITEM_BASE + 20).contains(&id) {
            let on = self.read_check(id);
            match id - ID_ITEM_BASE {
                0 => cfg.top_bar_show_app_menu = on,
                1 => cfg.top_bar_show_cc = on,
                2 => cfg.top_bar_show_hidden = on,
                3 => cfg.top_bar_show_sound = on,
                4 => cfg.top_bar_show_wifi = on,
                5 => cfg.top_bar_show_battery = on,
                6 => cfg.top_bar_show_search = on,
                7 => cfg.top_bar_show_clock = on,
                8 => cfg.dock_tray_native_quick_settings = on,
                _ => {}
            }
            return MenuBarUiCommand::Changed;
        }
        if (ID_BEHAV_BASE..ID_BEHAV_BASE + 20).contains(&id) {
            let on = self.read_check(id);
            match id - ID_BEHAV_BASE {
                0 => cfg.clean_top_bar_desktop_only = on,
                1 => cfg.game_mode_pause = on,
                2 => cfg.secondary_display_enabled = on,
                3 => cfg.w_clock.use_24h = Some(on),
                4 => cfg.w_clock.show_seconds = on,
                5 => cfg.w_clock.show_date = on,
                6 => cfg.tb_match_wallpaper = on,
                _ => {}
            }
            return MenuBarUiCommand::Changed;
        }
        if (ID_QS_BASE..ID_QS_BASE + 20).contains(&id) {
            let on = self.read_check(id);
            match id - ID_QS_BASE {
                0 => cfg.qs_show_connectivity = on,
                1 => cfg.qs_show_toggles = on,
                2 => cfg.qs_show_actions = on,
                3 => cfg.qs_show_media = on,
                4 => cfg.qs_show_brightness = on,
                5 => cfg.qs_show_volume = on,
                6 => cfg.qs_show_battery = on,
                7 => cfg.qs_show_audio_out = on,
                8 => cfg.qs_show_settings_btn = on,
                _ => {}
            }
            return MenuBarUiCommand::Changed;
        }
        match id {
            ID_APPLY_NUM => {
                if let Ok(v) = self.read_text(ID_HEIGHT).parse::<u8>() {
                    cfg.top_bar_height_px = v.clamp(24, 42);
                }
                if let Ok(v) = self.read_text(ID_OPACITY).parse::<u8>() {
                    cfg.top_bar_opacity_pct = v.min(100);
                }
                self.set_text(ID_HEIGHT, &cfg.top_bar_height_px.to_string());
                self.set_text(ID_OPACITY, &cfg.top_bar_opacity_pct.to_string());
                return MenuBarUiCommand::Changed;
            }
            ID_BG_COLOR => {
                if let Some(c) = self.pick_color(cfg.top_bar_custom_bg_rgb) {
                    cfg.top_bar_custom_bg_rgb = Some(c);
                    return MenuBarUiCommand::Changed;
                }
            }
            ID_TEXT_COLOR => {
                if let Some(c) = self.pick_color(cfg.top_bar_custom_text_rgb) {
                    cfg.top_bar_custom_text_rgb = Some(c);
                    return MenuBarUiCommand::Changed;
                }
            }
            ID_START_MIN => {
                cfg.start_minimized = self.read_check(ID_START_MIN);
                return MenuBarUiCommand::Changed;
            }
            ID_STARTUP => return MenuBarUiCommand::StartupChanged(self.read_check(ID_STARTUP)),
            ID_RESET_COLORS => {
                cfg.top_bar_custom_bg_rgb = None;
                cfg.top_bar_custom_text_rgb = None;
                return MenuBarUiCommand::Changed;
            }
            ID_RESET_ALL => return MenuBarUiCommand::ResetAll,
            ID_OPEN_CONFIG => return MenuBarUiCommand::OpenConfig,
            ID_QUIT => return MenuBarUiCommand::Quit,
            _ => {}
        }
        MenuBarUiCommand::None
    }
}

pub fn register_menu_bar_ui_class(
    hinst: HINSTANCE,
    wndproc: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
) {
    REGISTER_ONCE.call_once(|| unsafe {
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: MENU_BAR_UI_CLASS,
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);
    });
}
