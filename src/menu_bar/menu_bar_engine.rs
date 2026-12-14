use crate::bar_render_support::{
    launch_app_path,
};
use crate::config::{
    AppConfig,
    CleanTopBarEdge,
    CleanTopBarStyle,
    MacDockEdge,
    save_config,
    to_wide,
};
use crate::dock_themes::{
    CleanTopBarItem,
    ControlCenterPage,
    TopBarPopoverKind,
};
use crate::system_media::{
    CcSnapshot,
};
use std::collections::{
    HashMap,
};
use std::ffi::{
    c_void,
};
use std::mem::{
    size_of,
};
use std::time::{
    Duration,
    Instant,
};
use windows::core::{
    PCWSTR,
    w,
};
use windows::Win32::Foundation::{
    HINSTANCE,
    HWND,
    LRESULT,
    POINT,
    RECT,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW,
    MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
    MonitorFromPoint,
};
use windows::Win32::UI::Shell::{
    ShellExecuteW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput,
    INPUT,
    INPUT_0,
    INPUT_KEYBOARD,
    KEYBDINPUT,
    KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP,
    VIRTUAL_KEY,
    VK_LWIN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ASFW_ANY,
    AllowSetForegroundWindow,
    AppendMenuW,
    CreatePopupMenu,
    DestroyMenu,
    GetCursorPos,
    GetForegroundWindow,
    HMENU,
    HWND_TOPMOST,
    IsWindow,
    MF_GRAYED,
    MF_POPUP,
    MF_SEPARATOR,
    MF_STRING,
    RegisterWindowMessageW,
    SWP_NOACTIVATE,
    SWP_NOMOVE,
    SWP_NOSIZE,
    SWP_SHOWWINDOW,
    SW_SHOWNORMAL,
    SetForegroundWindow,
    SetWindowPos,
};

use super::types::MacDockAction;
use super::shared_graphics::SharedGraphicsContext;
use super::top_bar_pane::{
    TopBarPane,
    TopBarPaneHostCommand, TopBarPopoverClickRoute,
    TopBarPopoverHostCommand, TopBarRenderTarget, TopBarState,
};

pub(crate) struct MenuBarInputResult {
    pub(crate) action: MacDockAction,
    pub(crate) mark_all_dirty: bool,
}

/// Host operations that still require legacy dock-owned menu/tray resources.
pub(crate) enum MenuBarPaneReleaseOutcome {
    Action(MacDockAction),
    ShowEmptyDockMenu(POINT),
    ToggleHiddenTrayOverflow {
        pane_hwnd: HWND,
        bar_spec: super::types::TrayBarSpec,
    },
}

/// Owns the top-menu-bar state and its shared graphics/backdrop resources independently
/// of the legacy dock state. The combined renderer borrows these same instances when needed.
pub(crate) struct MenuBarEngine {
    pub(super) hinst: HINSTANCE,
    pub(super) top_bar: TopBarState,
    /// One shared resource owner for the menu bar and the retained combined dock renderer.
    pub(super) graphics: SharedGraphicsContext,
    /// Process and AUMID caches shared by foreground-label lookup and dock window inventory.
    pub(super) proc_cache: std::collections::HashMap<u32, (String, String)>,
    pub(super) hwnd_aumid_cache: std::collections::HashMap<isize, String>,
    pub(super) shell_hook_msg: u32,
    pub(super) win_event_hooks_active: bool,
    /// Standalone event-driven monitor reconciliation state.
    pub(super) dirty_windows: bool,
    pub(super) last_full_sync: Instant,
    pub(super) last_idle_check: Instant,
    /// Per-monitor backdrop cache shared by the menu bar and combined dock renderer.
    pub(super) monitor_backdrops: Vec<super::backdrop_cache::MonitorBackdropPane>,
}

impl MenuBarEngine {
    pub(crate) fn set_win_event_hooks_active(&mut self, active: bool) {
        self.win_event_hooks_active = active;
    }

    pub(crate) fn shell_hook_msg(&self) -> u32 {
        self.shell_hook_msg
    }

    /// Destroys menu-bar HWNDs and per-monitor backdrop surfaces while keeping
    /// reusable factory/resource owners available for a later enable.
    pub(crate) fn disable(&mut self) {
        self.top_bar.popover.destroy();
        for mut pane in self.top_bar.panes.drain(..) {
            pane.destroy();
        }
        for mut backdrop in self.monitor_backdrops.drain(..) {
            backdrop.clear();
        }
        self.proc_cache.clear();
        self.dirty_windows = true;
        self.last_full_sync = Instant::now() - Duration::from_secs(60);
        self.graphics.solid_brush = None;
        self.graphics.dc_rt = None;
        self.top_bar.vol_osd_until = None;
    }

    /// Releases the menu bar's reusable Direct2D/DirectWrite/WIC resources after windows
    /// and monitor surfaces have been torn down.
    pub(crate) fn cleanup(&mut self) {
        self.disable();
        self.graphics.tf_tip = None;
        self.graphics.tf_left = None;
        self.graphics.tf_left_key = (0, 0);
        self.graphics.tf_clock = None;
        self.graphics.tf_clock_key = (0, 0, 0);
        self.graphics.tf_clock_fit = None;
        self.graphics.tf_clock_fit_key = (0, 0, 0);
        self.graphics.tf_input = None;
        self.graphics.tf_input_sub = None;
        self.graphics.tf_mono = None;
        self.graphics.tf_top_bold = None;
        self.graphics.tf_top_reg = None;
        self.graphics.tf_pop_left = None;
        self.graphics.d2d = None;
        self.graphics.dw = None;
        self.graphics.wic = None;
    }

    /// Fallback full-enumeration interval: event-driven when ShellHook and WinEvent hooks are healthy.
    pub(crate) fn fallback_full_sync_interval(&self) -> Duration {
        if self.shell_hook_msg != 0 && self.win_event_hooks_active {
            Duration::from_secs(30)
        } else {
            Duration::from_secs(4)
        }
    }

    /// Marks the standalone menu-bar monitor inventory stale after a shell or display event.
    pub(crate) fn invalidate_windows(&mut self) {
        self.dirty_windows = true;
    }

    /// Marks every top-bar pane for repaint without touching legacy dock panes.
    pub(crate) fn mark_dirty_paint(&mut self) {
        self.top_bar.mark_dirty_paint();
    }

    /// Applies the event-driven ShellHook path and coalesces monitor/window refreshes.
    pub(crate) fn handle_shell_hook(
        &mut self,
        hook_code: u32,
        hwnd: HWND,
        cfg: &AppConfig,
    ) -> bool {
        const HSHELL_WINDOWDESTROYED: u32 = 2;
        const HSHELL_FLASH: u32 = 0x8006;

        let raw = hwnd.0 as isize;
        if raw != 0 && hook_code != HSHELL_FLASH {
            if hook_code == HSHELL_WINDOWDESTROYED {
                self.hwnd_aumid_cache.remove(&raw);
            }
        }

        self.dirty_windows = true;
        self.top_bar.mark_dirty_paint();
        if self.last_full_sync.elapsed() >= Duration::from_millis(65) {
            self.tick(cfg);
            false
        } else {
            true
        }
    }

    /// Owns the complete standalone menu-bar monitor refresh and tick lifecycle.
    /// This path never creates DockMonitorPane records or invokes the legacy dock engine.
    pub(crate) fn tick(&mut self, cfg: &AppConfig) {
        if !cfg.mac_dock_enabled {
            if !self.top_bar.panes.is_empty() || self.top_bar.popover.visible {
                self.disable();
            }
            return;
        }

        let now = Instant::now();
        let full_sync_due = self.top_bar.panes.is_empty()
            || self.dirty_windows
            || now.duration_since(self.last_full_sync) >= self.fallback_full_sync_interval();
        if full_sync_due {
            if self.refresh_foreground_app_label(unsafe { GetForegroundWindow() }) {
                self.top_bar.mark_dirty_paint();
            }
            self.reconcile_standalone_monitors(cfg.secondary_display_enabled, &[]);
            self.last_full_sync = now;
            self.dirty_windows = false;
        }

        let mut cursor = POINT::default();
        let got_cursor = unsafe { GetCursorPos(&mut cursor).is_ok() };
        self.tick_standalone_monitors(cfg, cursor, got_cursor);
    }

    /// Low-frequency fallback poll for a quiet standalone menu bar.
    pub(crate) fn tick_idle_poll(&mut self, cfg: &AppConfig) {
        if !cfg.mac_dock_enabled {
            return;
        }
        let now = Instant::now();
        let top_bar_dirty = self.top_bar.panes.iter().any(|pane| pane.dirty);
        let refresh_due = now.duration_since(self.last_idle_check) >= Duration::from_millis(240);
        if self.top_bar.panes.is_empty() || self.dirty_windows || top_bar_dirty || refresh_due {
            self.last_idle_check = now;
            self.tick(cfg);
        }
    }

    /// Explicit sync used after settings, monitor or shell changes.
    pub(crate) fn sync(&mut self, cfg: &AppConfig) {
        self.dirty_windows = true;
        self.top_bar.mark_dirty_paint();
        self.tick(cfg);
    }

    /// Applies the system-tray snapshot shared by the menu bar and Control Center.
    pub(crate) fn sync_tray_snapshot(&mut self, cc: &CcSnapshot, cfg: &AppConfig) {
        let (changed, qs_changed) = self.top_bar.apply_cc_snapshot(cc);
        if changed {
            self.top_bar.mark_dirty_paint();
        }
        if (changed || qs_changed) && self.top_bar.popover.visible {
            self.render_popover(cfg);
        }
    }

    /// Applies live audio-band data to the top-bar visualizer.
    pub(crate) fn sync_audio_bands(&mut self, raw_bands: &[f32; 12]) {
        if self.top_bar.apply_audio_bands(raw_bands) {
            self.top_bar.mark_dirty_paint();
        }
    }

    /// Applies the latest media session metadata and refreshes an open Control Center.
    pub(crate) fn sync_media_status(
        &mut self,
        title: &str,
        artist: &str,
        is_playing: bool,
        cfg: &AppConfig,
    ) {
        if self.top_bar.apply_media_status(title, artist, is_playing)
            && self.top_bar.popover.visible
            && self.top_bar.popover.kind == TopBarPopoverKind::ControlCenter
        {
            self.render_popover(cfg);
        }
    }

    /// Forces the menu-bar clock/layout pass after a locale or clock-format change.
    pub(crate) fn force_clock_refresh(&mut self, cfg: &AppConfig) {
        if !self.top_bar.panes.is_empty() {
            self.top_bar.mark_dirty_paint();
        }
        self.tick(cfg);
    }

    /// The standalone menu bar uses the low-frequency idle poll rather than the dock animation timer.
    pub(crate) fn desired_timer_ms_with_fps(&self, _cfg: &AppConfig, _effective_fps: u32) -> u32 {
        0
    }

    pub(crate) fn new(hinst: HINSTANCE) -> Self {
        let now = Instant::now();
        Self {
            hinst,
            top_bar: TopBarState::new(),
            graphics: SharedGraphicsContext::new(),
            proc_cache: std::collections::HashMap::new(),
            hwnd_aumid_cache: std::collections::HashMap::new(),
            shell_hook_msg: unsafe { RegisterWindowMessageW(w!("SHELLHOOK")) },
            win_event_hooks_active: false,
            dirty_windows: true,
            last_full_sync: now - Duration::from_secs(60),
            last_idle_check: now - Duration::from_secs(60),
            monitor_backdrops: Vec::new(),
        }
    }

    pub(crate) fn owns_hwnd(&self, hwnd: HWND) -> bool {
        self.top_bar.owns_hwnd(hwnd)
    }

    pub(crate) fn handle_nchittest(&self, hwnd: HWND, sx: i32, sy: i32) -> LRESULT {
        self.top_bar.handle_nchittest(hwnd, sx, sy)
    }

    pub(crate) fn handle_set_cursor(&self, hwnd: HWND) -> LRESULT {
        self.top_bar.handle_set_cursor(hwnd)
    }

    /// Tracks and applies pointer movement, then repaints the affected menu-bar surface.
    pub(crate) fn handle_pointer_move(
        &mut self,
        hwnd: HWND,
        cfg: &AppConfig,
    ) -> MenuBarInputResult {
        if !self.top_bar.track_mouse_leave_for_hwnd(hwnd) {
            return MenuBarInputResult {
                action: MacDockAction::None,
                mark_all_dirty: false,
            };
        }
        let mut point = POINT::default();
        let cursor = unsafe { GetCursorPos(&mut point).ok().map(|_| point) };
        let result = self.top_bar.update_pointer_from_cursor(hwnd, cursor);
        match result.render_target {
            Some(TopBarRenderTarget::Popover) => self.render_popover(cfg),
            Some(TopBarRenderTarget::Pane(pane_index)) => {
                self.render_pane_at_index(pane_index, cfg)
            }
            None => {}
        }
        MenuBarInputResult {
            action: result.action,
            mark_all_dirty: result.mark_all_dirty,
        }
    }

    /// Clears hover/drag state for a leaving top-bar or popover HWND and repaints it.
    pub(crate) fn handle_pointer_leave(&mut self, hwnd: HWND, cfg: &AppConfig) {
        match self.top_bar.clear_pointer_state_for_hwnd(hwnd) {
            Some(TopBarRenderTarget::Popover) => self.render_popover(cfg),
            Some(TopBarRenderTarget::Pane(pane_index)) => {
                self.render_pane_at_index(pane_index, cfg)
            }
            None => {}
        }
    }

    /// Applies a pointer-down to its top-bar surface and presents the pressed state.
    pub(crate) fn handle_pointer_down(
        &mut self,
        hwnd: HWND,
        lx: f32,
        ly: f32,
        cfg: &AppConfig,
    ) {
        match self.top_bar.press_pointer(hwnd, lx, ly) {
            Some(TopBarRenderTarget::Popover) => self.render_popover(cfg),
            Some(TopBarRenderTarget::Pane(pane_index)) => {
                self.render_pane_at_index(pane_index, cfg)
            }
            None => {}
        }
    }

    /// Applies mouse-wheel scrolling/volume state and presents the corresponding popover.
    pub(crate) fn handle_mouse_wheel(
        &mut self,
        hwnd: HWND,
        delta: i16,
        cfg: &mut AppConfig,
    ) -> MenuBarInputResult {
        let result = self.top_bar.handle_mouse_wheel(hwnd, delta, cfg);
        if result.render_popover {
            self.render_popover(cfg);
        }
        MenuBarInputResult {
            action: result.action,
            mark_all_dirty: result.mark_all_dirty,
        }
    }

    /// Handles pointer release on the popover surface, including its routed host commands.
    /// Returns None when the release HWND belongs to a top-bar pane rather than the popover.
    pub(crate) fn handle_popover_pointer_up(
        &mut self,
        hwnd: HWND,
        lx: f32,
        ly: f32,
        cfg: &AppConfig,
    ) -> Option<MenuBarInputResult> {
        if hwnd.0.is_null() || hwnd != self.top_bar.popover.hwnd {
            return None;
        }
        if let Some(result) = self.top_bar.finish_popover_slider_drag(lx) {
            self.render_popover(cfg);
            return Some(MenuBarInputResult {
                action: result.action,
                mark_all_dirty: result.mark_all_dirty,
            });
        }
        let Some(hit) = self.top_bar.popover.hit_at(lx, ly) else {
            return Some(MenuBarInputResult {
                action: MacDockAction::None,
                mark_all_dirty: false,
            });
        };
        let (action, mark_all_dirty) = match self.top_bar.route_popover_click(&hit, lx) {
            TopBarPopoverClickRoute::State(result) => {
                if result.render_popover {
                    self.render_popover(cfg);
                }
                if result.focus_popover {
                    unsafe {
                        let _ = SetForegroundWindow(self.top_bar.popover.hwnd);
                        let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetFocus(
                            Some(self.top_bar.popover.hwnd),
                        );
                    }
                }
                (result.action, result.mark_all_dirty)
            }
            TopBarPopoverClickRoute::Navigation(navigation) => {
                self.promote_popover_to_cc_page(navigation.page, cfg);
                (navigation.action, false)
            }
            TopBarPopoverClickRoute::HostCommand(command) => {
                let action = match command {
                    TopBarPopoverHostCommand::OpenBluetoothSettings => {
                        unsafe {
                            let _ = AllowSetForegroundWindow(ASFW_ANY);
                        }
                        self.top_bar.hide_popover();
                        launch_app_path("ms-settings:bluetooth");
                        MacDockAction::None
                    }
                    TopBarPopoverHostCommand::ScanCastSystem => {
                        self.top_bar.hide_popover();
                        unsafe {
                            let _ = AllowSetForegroundWindow(ASFW_ANY);
                        }
                        MacDockAction::TrayOpenCast
                    }
                    TopBarPopoverHostCommand::OpenDisplaySettings => {
                        unsafe {
                            let _ = AllowSetForegroundWindow(ASFW_ANY);
                        }
                        self.top_bar.hide_popover();
                        launch_app_path("ms-settings:display");
                        MacDockAction::None
                    }
                    TopBarPopoverHostCommand::OpenPowerSettings => {
                        unsafe {
                            let _ = AllowSetForegroundWindow(ASFW_ANY);
                        }
                        self.top_bar.hide_popover();
                        launch_app_path("ms-settings:powersleep");
                        MacDockAction::None
                    }
                    TopBarPopoverHostCommand::OpenWindowsSettings => {
                        unsafe {
                            let _ = AllowSetForegroundWindow(ASFW_ANY);
                        }
                        self.top_bar.hide_popover();
                        launch_app_path("ms-settings:");
                        MacDockAction::None
                    }
                    TopBarPopoverHostCommand::OpenSoundSettings => {
                        unsafe {
                            let _ = AllowSetForegroundWindow(ASFW_ANY);
                        }
                        self.top_bar.hide_popover();
                        launch_app_path("ms-settings:sound");
                        MacDockAction::None
                    }
                    TopBarPopoverHostCommand::OpenWifiSettings => {
                        unsafe {
                            let _ = AllowSetForegroundWindow(ASFW_ANY);
                        }
                        self.top_bar.hide_popover();
                        launch_app_path("ms-settings:network-wifi");
                        MacDockAction::None
                    }
                    TopBarPopoverHostCommand::OpenNotifications => {
                        self.top_bar.hide_popover();
                        send_win_chord(0x4E);
                        MacDockAction::None
                    }
                };
                (action, false)
            }
            TopBarPopoverClickRoute::Action(action) => (action, false),
            TopBarPopoverClickRoute::Unhandled => (MacDockAction::None, false),
        };
        Some(MenuBarInputResult {
            action,
            mark_all_dirty,
        })
    }

    pub(crate) fn popover_hwnd(&self) -> HWND {
        self.top_bar.popover_hwnd()
    }

    pub(crate) fn handle_window_deactivate(&mut self, hwnd: HWND) {
        self.top_bar.handle_window_deactivate(hwnd);
    }

    pub(crate) fn is_control_center_popover_open(&self) -> bool {
        self.top_bar.is_control_center_popover_open()
    }

    pub(crate) fn handle_popover_keydown(
        &mut self,
        hwnd: HWND,
        vk: u16,
        cfg: &AppConfig,
    ) -> MacDockAction {
        let result = self.top_bar.handle_popover_keydown(hwnd, vk);
        if result.render {
            self.render_popover(cfg);
        }
        result.action
    }

    pub(crate) fn handle_popover_char(&mut self, hwnd: HWND, ch_code: u32, cfg: &AppConfig) {
        if self.top_bar.handle_popover_char(hwnd, ch_code) {
            self.render_popover(cfg);
        }
    }

    /// Presents one owned menu-bar pane using this engine's shared graphics/backdrop resources.
    pub(super) fn render_pane_at_index(
        &mut self,
        pane_index: usize,
        cfg: &AppConfig,
    ) {
        if pane_index >= self.top_bar.panes.len() || pane_index >= self.monitor_backdrops.len() {
            return;
        }
        let mut monitor_backdrop = self.monitor_backdrops.remove(pane_index);
        let mut pane = self.top_bar.panes.remove(pane_index);
        pane.render_and_present(
            self.hinst,
            &mut self.graphics,
            &self.top_bar,
            &mut monitor_backdrop.backdrop,
            cfg,
        );
        self.monitor_backdrops.insert(pane_index, monitor_backdrop);
        self.top_bar.panes.insert(pane_index, pane);
    }
    /// Advances one top-bar monitor pane using this owner's module handle and graphics context.
    pub(super) fn tick_pane(
        &mut self,
        pane: &mut TopBarPane,
        backdrop: &mut super::backdrop_cache::MonitorBackdropCache,
        cfg: &AppConfig,
        cursor: POINT,
        got_cursor: bool,
    ) {
        self.top_bar.tick_pane(
            pane,
            self.hinst,
            &mut self.graphics,
            backdrop,
            cfg,
            cursor,
            got_cursor,
        );
    }

    /// Ticks the standalone menu-bar monitor panes against the shared per-monitor backdrop cache.
    pub(crate) fn tick_standalone_monitors(
        &mut self,
        cfg: &AppConfig,
        cursor: POINT,
        got_cursor: bool,
    ) {
        let mut panes = std::mem::take(&mut self.top_bar.panes);
        let mut backdrops = std::mem::take(&mut self.monitor_backdrops);
        for (index, pane) in panes.iter_mut().enumerate() {
            if let Some(monitor_backdrop) = backdrops.get_mut(index) {
                self.tick_pane(
                    pane,
                    &mut monitor_backdrop.backdrop,
                    cfg,
                    cursor,
                    got_cursor,
                );
            } else {
                let mut fallback_backdrop = super::backdrop_cache::MonitorBackdropCache::new();
                self.tick_pane(
                    pane,
                    &mut fallback_backdrop,
                    cfg,
                    cursor,
                    got_cursor,
                );
            }
        }
        self.top_bar.panes = panes;
        self.monitor_backdrops = backdrops;
    }

    /// Refreshes the active-application label used by the standalone menu bar.
    /// Process/AUMID caches remain shared with the host to avoid duplicate shell lookups.
    pub(super) fn refresh_foreground_app_label(&mut self, foreground_hwnd: HWND) -> bool {
        let foreground = super::window_inventory::collect_foreground_window(
            foreground_hwnd,
            &mut self.proc_cache,
            &mut self.hwnd_aumid_cache,
        );
        let full_title = super::window_inventory::foreground_app_full_title(foreground.as_ref());
        let app_title = super::helpers::truncate_title(&full_title, 22);
        let changed = self.top_bar.fg_full_title != full_title
            || self.top_bar.fg_app_title != app_title;
        self.top_bar.fg_full_title = full_title;
        self.top_bar.fg_app_title = app_title;
        changed
    }

    /// Reconciles standalone menu-bar panes and the shared backdrop cache without creating dock panes.
    /// The optional previous dock monitor identities are plain geometry snapshots used only when
    /// transitioning from combined mode and no prior TopBarPane exists for a display.
    pub(super) fn reconcile_standalone_monitors(
        &mut self,
        include_secondary: bool,
        previous_dock_monitors: &[(RECT, bool)],
    ) {
        let mut infos = crate::taskbar_hide::TaskbarHider::query_all_monitors();
        if infos.is_empty() {
            infos.push(windows::Win32::Graphics::Gdi::MONITORINFO {
                cbSize: std::mem::size_of::<windows::Win32::Graphics::Gdi::MONITORINFO>() as u32,
                rcMonitor: RECT {
                    left: 0,
                    top: 0,
                    right: 1920,
                    bottom: 1200,
                },
                rcWork: RECT {
                    left: 0,
                    top: 0,
                    right: 1920,
                    bottom: 1200,
                },
                dwFlags: 1,
            });
        }
        infos.sort_by_key(|monitor| {
            let is_primary = (monitor.dwFlags & 1) != 0;
            (!is_primary, monitor.rcMonitor.left, monitor.rcMonitor.top)
        });
        if !include_secondary && infos.len() > 1 {
            infos.truncate(1);
        }

        let mut old_top_bars = std::mem::take(&mut self.top_bar.panes);
        let mut old_backdrops = std::mem::take(&mut self.monitor_backdrops);
        let mut next_top_bars = Vec::with_capacity(infos.len());
        let mut next_backdrops = Vec::with_capacity(infos.len());

        for (index, monitor) in infos.into_iter().enumerate() {
            let is_primary = index == 0;
            let previous_rect = old_top_bars
                .iter()
                .find(|pane| pane.is_primary == is_primary)
                .map(|pane| pane.monitor_rect)
                .or_else(|| {
                    previous_dock_monitors
                        .iter()
                        .find(|(_, was_primary)| *was_primary == is_primary)
                        .map(|(rect, _)| *rect)
                })
                .unwrap_or(monitor.rcMonitor);

            let top_bar_pos = old_top_bars
                .iter()
                .position(|pane| pane.monitor_rect == previous_rect)
                .or_else(|| old_top_bars.iter().position(|pane| pane.is_primary == is_primary))
                .or_else(|| if !old_top_bars.is_empty() { Some(0) } else { None });
            let mut top_bar = if let Some(position) = top_bar_pos {
                old_top_bars.swap_remove(position)
            } else {
                TopBarPane::new()
            };
            top_bar.set_monitor_context(monitor.rcMonitor, is_primary);

            let backdrop_pos = old_backdrops
                .iter()
                .position(|backdrop| backdrop.monitor_rect == previous_rect)
                .or_else(|| {
                    old_backdrops
                        .iter()
                        .position(|backdrop| backdrop.monitor_rect == monitor.rcMonitor)
                })
                .or_else(|| if !old_backdrops.is_empty() { Some(0) } else { None });
            let mut monitor_backdrop = if let Some(position) = backdrop_pos {
                old_backdrops.swap_remove(position)
            } else {
                super::backdrop_cache::MonitorBackdropPane::new(monitor.rcMonitor)
            };
            monitor_backdrop.monitor_rect = monitor.rcMonitor;

            next_top_bars.push(top_bar);
            next_backdrops.push(monitor_backdrop);
        }

        for mut unused in old_top_bars {
            unused.destroy();
        }
        for mut unused in old_backdrops {
            unused.clear();
        }

        self.top_bar.panes = next_top_bars;
        self.monitor_backdrops = next_backdrops;
    }

    /// Computes work-area reserves for the standalone menu bar from its own monitor state.
    pub(super) fn peek_work_area_reserves(
        &self,
        cfg: &AppConfig,
    ) -> Vec<(RECT, crate::taskbar_hide::TaskbarEdge, i32)> {
        let want_top_bar = cfg.is_clean_top_bar_active() && !cfg.clean_top_bar_desktop_only;
        if !want_top_bar || self.top_bar.panes.is_empty() {
            return Vec::new();
        }
        let top_edge = match cfg.clean_top_bar_edge {
            CleanTopBarEdge::Top => crate::taskbar_hide::TaskbarEdge::Top,
            CleanTopBarEdge::Bottom | CleanTopBarEdge::BottomStacked => {
                crate::taskbar_hide::TaskbarEdge::Bottom
            }
        };
        let reserve_dip = if cfg.resolved_clean_top_bar_floating() {
            36.0
        } else {
            30.0
        };
        self.top_bar
            .panes
            .iter()
            .map(|pane| {
                (
                    pane.monitor_rect,
                    top_edge,
                    (reserve_dip * pane.dpi_u.max(0.75)).ceil() as i32,
                )
            })
            .collect()
    }

    /// Ensures standalone top-bar HWNDs are ready before the shell work area is reserved.
    pub(crate) fn desired_work_area_reserves(
        &mut self,
        cfg: &AppConfig,
    ) -> Vec<(RECT, crate::taskbar_hide::TaskbarEdge, i32)> {
        if !cfg.is_clean_top_bar_active() || cfg.clean_top_bar_desktop_only {
            return Vec::new();
        }
        for pane in &mut self.top_bar.panes {
            let _ = pane.ensure_window(self.hinst, pane.is_primary);
            pane.update_dpi();
        }
        self.peek_work_area_reserves(cfg)
    }

    /// Reasserts topmost placement for visible menu-bar panes and keeps each backdrop behind its HWND.
    pub(crate) fn ensure_panes_topmost(&mut self) {
        unsafe {
            for pane in &mut self.top_bar.panes {
                if pane.shown && !pane.hwnd.0.is_null() {
                    let _ = SetWindowPos(
                        pane.hwnd,
                        Some(HWND_TOPMOST),
                        0,
                        0,
                        0,
                        0,
                        SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
                    );
                    pane.backdrop.ensure_behind(pane.hwnd);
                }
            }
        }
    }

    /// Resolves and presents a top-bar pane release. Only the two legacy native menu/tray
    /// operations are returned to the parent engine as explicit host requests.

    fn glass_menu_theme(&self, cfg: &AppConfig) -> crate::glass_menu::GlassMenuTheme {
        super::compute_dock_glass_menu_theme(cfg)
    }

    fn menu_host_target(&self, fallback_hwnd: HWND) -> (HWND, RECT) {
        let fallback_monitor = self
            .top_bar
            .pane_idx_for_hwnd(fallback_hwnd)
            .and_then(|index| self.top_bar.panes.get(index))
            .map(|pane| pane.monitor_rect)
            .unwrap_or(RECT::default());
        (
            self.top_bar.menu_hwnd(fallback_hwnd),
            self.top_bar.menu_mon_rect(fallback_monitor),
        )
    }

    fn track_menu(
        &self,
        menu_hwnd: HWND,
        menu: HMENU,
        point: POINT,
        monitor: RECT,
        cfg: &AppConfig,
    ) -> usize {
        unsafe {
            crate::glass_menu::track_hmenu_as_glass(
                self.hinst,
                menu_hwnd,
                menu,
                point,
                cfg.mac_dock_edge,
                monitor,
                self.glass_menu_theme(cfg),
            )
        }
    }

    fn show_empty_menu(
        &mut self,
        fallback_hwnd: HWND,
        point: POINT,
        cfg: &mut AppConfig,
    ) -> MacDockAction {
        let (menu_hwnd, monitor) = self.menu_host_target(fallback_hwnd);
        if menu_hwnd.0.is_null() {
            self.top_bar.menu_open = false;
            return MacDockAction::None;
        }
        self.top_bar.menu_open = true;
        let mut action = MacDockAction::None;
        let mut keep_focus = false;
        unsafe {
            let previous_foreground = super::menu_commands::force_foreground_for_menu(menu_hwnd);
            if let Ok(menu) = CreatePopupMenu() {
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_DOCK_TASKMGR, "Task Manager");
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_DOCK_SHOW_DESKTOP, "Show Desktop");
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_DOCK_EXPLORER, "File Explorer");
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

                if cfg.is_dock_bar_on() {
                    super::menu_commands::add_checked_item(
                        menu,
                        super::menu_commands::IDM_CLEAN_TOPBAR_DESK_ONLY,
                        "Top Bar: Desktop Only (Hide in Apps)",
                        cfg.clean_top_bar_desktop_only,
                    );
                    if let Ok(submenu) = CreatePopupMenu() {
                        super::menu_commands::add_checked_item(
                            submenu,
                            super::menu_commands::IDM_CLEAN_TOPBAR_TOP,
                            "Position: Top of Screen (Up)",
                            cfg.clean_top_bar_edge == CleanTopBarEdge::Top,
                        );
                        super::menu_commands::add_checked_item(
                            submenu,
                            super::menu_commands::IDM_CLEAN_TOPBAR_BOT,
                            "Position: Bottom of Screen",
                            cfg.clean_top_bar_edge == CleanTopBarEdge::Bottom,
                        );
                        super::menu_commands::add_checked_item(
                            submenu,
                            super::menu_commands::IDM_CLEAN_TOPBAR_STACKED,
                            "Position: Locked Below Bottom Dock",
                            cfg.clean_top_bar_edge == CleanTopBarEdge::BottomStacked,
                        );
                        let _ = AppendMenuW(submenu, MF_SEPARATOR, 0, PCWSTR::null());
                        super::menu_commands::add_checked_item(
                            submenu,
                            super::menu_commands::IDM_CLEAN_TOPBAR_AUTO,
                            "Style: Auto (Match Theme)",
                            cfg.clean_top_bar_style == CleanTopBarStyle::Auto,
                        );
                        super::menu_commands::add_checked_item(
                            submenu,
                            super::menu_commands::IDM_CLEAN_TOPBAR_FULL,
                            "Style: Full-Width macOS Bar",
                            cfg.clean_top_bar_style == CleanTopBarStyle::FullWidth,
                        );
                        super::menu_commands::add_checked_item(
                            submenu,
                            super::menu_commands::IDM_CLEAN_TOPBAR_FLOAT,
                            "Style: Floating Glass Pill",
                            cfg.clean_top_bar_style == CleanTopBarStyle::Floating,
                        );
                        let label = to_wide("Menu Bar Position & Style");
                        let _ = AppendMenuW(menu, MF_POPUP, submenu.0 as usize, PCWSTR(label.as_ptr()));
                    }
                    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                }
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_DOCK_SETTINGS, "Menu Bar Settings...");
                let command = self.track_menu(menu_hwnd, menu, point, monitor, cfg);
                let _ = DestroyMenu(menu);
                match command {
                    super::menu_commands::IDM_DOCK_TASKMGR => {
                        keep_focus = true;
                        launch_app_path("taskmgr.exe");
                    }
                    super::menu_commands::IDM_DOCK_SHOW_DESKTOP => {
                        keep_focus = true;
                        send_win_chord(0x44);
                    }
                    super::menu_commands::IDM_DOCK_EXPLORER => {
                        keep_focus = true;
                        launch_app_path("explorer.exe");
                    }
                    super::menu_commands::IDM_CLEAN_TOPBAR_TOGGLE => {
                        if cfg.is_dock_bar_on() {
                            cfg.clean_top_bar_enabled = !cfg.clean_top_bar_enabled;
                            save_config(cfg);
                            action = MacDockAction::ConfigUpdated;
                        }
                    }
                    super::menu_commands::IDM_CLEAN_TOPBAR_TOP => {
                        cfg.clean_top_bar_enabled = true;
                        cfg.set_clean_top_bar_edge(CleanTopBarEdge::Top);
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::menu_commands::IDM_CLEAN_TOPBAR_BOT => {
                        cfg.clean_top_bar_enabled = true;
                        cfg.set_clean_top_bar_edge(CleanTopBarEdge::Bottom);
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::menu_commands::IDM_CLEAN_TOPBAR_STACKED => {
                        cfg.clean_top_bar_enabled = true;
                        cfg.set_clean_top_bar_edge(CleanTopBarEdge::BottomStacked);
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::menu_commands::IDM_CLEAN_TOPBAR_AUTO => {
                        cfg.clean_top_bar_style = CleanTopBarStyle::Auto;
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::menu_commands::IDM_CLEAN_TOPBAR_FULL => {
                        cfg.clean_top_bar_style = CleanTopBarStyle::FullWidth;
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::menu_commands::IDM_CLEAN_TOPBAR_FLOAT => {
                        cfg.clean_top_bar_style = CleanTopBarStyle::Floating;
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::menu_commands::IDM_CLEAN_TOPBAR_DESK_ONLY => {
                        cfg.clean_top_bar_desktop_only = !cfg.clean_top_bar_desktop_only;
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::menu_commands::IDM_DOCK_SETTINGS => {
                        keep_focus = true;
                        action = MacDockAction::OpenSettingsDock;
                    }
                    _ => {}
                }
            }
            if !keep_focus {
                super::menu_commands::restore_prev_fg(menu_hwnd, previous_foreground);
            }
        }
        self.top_bar.menu_open = false;
        self.dirty_windows = true;
        self.top_bar.mark_dirty_paint();
        action
    }

    fn show_start_winx_menu(
        &mut self,
        fallback_hwnd: HWND,
        point: POINT,
        cfg: &mut AppConfig,
    ) -> MacDockAction {
        let (menu_hwnd, monitor) = self.menu_host_target(fallback_hwnd);
        if menu_hwnd.0.is_null() {
            return MacDockAction::None;
        }
        self.top_bar.menu_open = true;
        let mut action = MacDockAction::None;
        let mut keep_focus = false;
        unsafe {
            let previous_foreground = super::menu_commands::force_foreground_for_menu(menu_hwnd);
            if let Ok(menu) = CreatePopupMenu() {
                let items = [
                    (super::menu_commands::IDM_WINX_APPS, "Installed Apps"),
                    (super::menu_commands::IDM_WINX_POWER, "Power Options"),
                    (super::menu_commands::IDM_WINX_EVENTVWR, "Event Viewer"),
                    (super::menu_commands::IDM_WINX_SYSTEM, "System"),
                    (super::menu_commands::IDM_WINX_DEVMGMT, "Device Manager"),
                    (super::menu_commands::IDM_WINX_NETWORK, "Network Connections"),
                    (super::menu_commands::IDM_WINX_DISKMGMT, "Disk Management"),
                    (super::menu_commands::IDM_WINX_COMPMGMT, "Computer Management"),
                ];
                for (id, label) in items {
                    super::menu_commands::add_menu_item(menu, id, label);
                }
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_WINX_TERMINAL, "Terminal");
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_WINX_TERMINAL_ADMIN, "Terminal (Admin)");
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_DOCK_TASKMGR, "Task Manager");
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_WINX_SETTINGS, "Settings");
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_DOCK_EXPLORER, "File Explorer");
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_WINX_SEARCH, "Search");
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_WINX_RUN, "Run...");
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_DOCK_SHOW_DESKTOP, "Desktop");
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_WINX_LOCK, "Lock Screen");
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                super::menu_commands::append_clean_top_bar_quick_toggle(menu, cfg);
                super::menu_commands::add_menu_item(menu, super::menu_commands::IDM_DOCK_SETTINGS, "Menu Bar Settings...");

                let command = self.track_menu(menu_hwnd, menu, point, monitor, cfg);
                let _ = DestroyMenu(menu);
                match command {
                    super::menu_commands::IDM_WINX_APPS => { keep_focus = true; launch_app_path("ms-settings:appsfeatures"); }
                    super::menu_commands::IDM_WINX_POWER => { keep_focus = true; launch_app_path("ms-settings:powersleep"); }
                    super::menu_commands::IDM_WINX_EVENTVWR => { keep_focus = true; launch_app_path("eventvwr.msc"); }
                    super::menu_commands::IDM_WINX_SYSTEM => { keep_focus = true; launch_app_path("ms-settings:about"); }
                    super::menu_commands::IDM_WINX_DEVMGMT => { keep_focus = true; launch_app_path("devmgmt.msc"); }
                    super::menu_commands::IDM_WINX_NETWORK => { keep_focus = true; launch_app_path("ms-settings:network"); }
                    super::menu_commands::IDM_WINX_DISKMGMT => { keep_focus = true; launch_app_path("diskmgmt.msc"); }
                    super::menu_commands::IDM_WINX_COMPMGMT => { keep_focus = true; launch_app_path("compmgmt.msc"); }
                    super::menu_commands::IDM_WINX_TERMINAL => { keep_focus = true; launch_app_path("wt.exe"); }
                    super::menu_commands::IDM_WINX_TERMINAL_ADMIN => { keep_focus = true; super::menu_commands::run_as_admin("wt.exe"); }
                    super::menu_commands::IDM_DOCK_TASKMGR => { keep_focus = true; launch_app_path("taskmgr.exe"); }
                    super::menu_commands::IDM_WINX_SETTINGS => { keep_focus = true; launch_app_path("ms-settings:"); }
                    super::menu_commands::IDM_DOCK_EXPLORER => { keep_focus = true; launch_app_path("explorer.exe"); }
                    super::menu_commands::IDM_WINX_SEARCH => { keep_focus = true; send_win_chord(0x53); }
                    super::menu_commands::IDM_WINX_RUN => { keep_focus = true; send_win_chord(0x52); }
                    super::menu_commands::IDM_DOCK_SHOW_DESKTOP => { keep_focus = true; send_win_chord(0x44); }
                    super::menu_commands::IDM_WINX_LOCK => {
                        let verb = to_wide("open");
                        let file = to_wide("rundll32.exe");
                        let args = to_wide("user32.dll,LockWorkStation");
                        let _ = ShellExecuteW(None, PCWSTR(verb.as_ptr()), PCWSTR(file.as_ptr()),
                            PCWSTR(args.as_ptr()), PCWSTR::null(), SW_SHOWNORMAL);
                    }
                    super::menu_commands::IDM_CLEAN_TOPBAR_TOGGLE => {
                        cfg.clean_top_bar_enabled = !cfg.clean_top_bar_enabled;
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::menu_commands::IDM_DOCK_SETTINGS => {
                        keep_focus = true;
                        action = MacDockAction::OpenSettingsDock;
                    }
                    _ => {}
                }
            }
            if !keep_focus {
                super::menu_commands::restore_prev_fg(menu_hwnd, previous_foreground);
            }
        }
        self.top_bar.menu_open = false;
        self.dirty_windows = true;
        self.top_bar.mark_dirty_paint();
        action
    }

    pub(crate) fn handle_context_menu(
        &mut self,
        hwnd: HWND,
        lx: f32,
        ly: f32,
        cfg: &mut AppConfig,
    ) -> MacDockAction {
        let Some(request) = self.top_bar.context_menu_request(hwnd, lx, ly, cfg) else {
            return MacDockAction::None;
        };
        if request.open_start_menu {
            self.show_start_winx_menu(hwnd, request.point, cfg)
        } else {
            self.show_empty_menu(hwnd, request.point, cfg)
        }
    }

    pub(crate) fn handle_pointer_up(
        &mut self,
        hwnd: HWND,
        lx: f32,
        ly: f32,
        notify_hwnd: HWND,
        cfg: &mut AppConfig,
    ) -> MenuBarInputResult {
        if let Some(result) = self.handle_popover_pointer_up(hwnd, lx, ly, cfg) {
            if result.mark_all_dirty {
                self.top_bar.mark_dirty_paint();
            }
            return result;
        }
        let outcome = self.handle_pane_pointer_up(hwnd, lx, ly, cfg);
        let action = match outcome {
            None => MacDockAction::None,
            Some(MenuBarPaneReleaseOutcome::Action(action)) => action,
            Some(MenuBarPaneReleaseOutcome::ShowEmptyDockMenu(point)) => {
                self.show_empty_menu(hwnd, point, cfg)
            }
            Some(MenuBarPaneReleaseOutcome::ToggleHiddenTrayOverflow { pane_hwnd, bar_spec }) => {
                super::toggle_hidden_tray_overflow(
                    self.hinst,
                    pane_hwnd,
                    notify_hwnd,
                    bar_spec,
                    self.glass_menu_theme(cfg),
                );
                MacDockAction::None
            }
        };
        MenuBarInputResult { action, mark_all_dirty: false }
    }

    pub(crate) fn show_pending_tray_overflow_fallback(
        &mut self,
        notify_hwnd: HWND,
        cfg: &AppConfig,
    ) {
        let Some(request) = super::take_pending_tray_overflow_fallback() else {
            return;
        };
        if self.top_bar.menu_open {
            return;
        }
        let theme = self.glass_menu_theme(cfg);
        let candidate = HWND(request.dock_hwnd as *mut c_void);
        let menu_hwnd = unsafe {
            if !candidate.0.is_null() && IsWindow(Some(candidate)).as_bool() {
                candidate
            } else {
                let fallback = self.top_bar.menu_hwnd(notify_hwnd);
                if !fallback.0.is_null() && IsWindow(Some(fallback)).as_bool() {
                    fallback
                } else {
                    notify_hwnd
                }
            }
        };
        if menu_hwnd.0.is_null() {
            return;
        }
        self.top_bar.menu_open = true;
        unsafe {
            let previous_foreground = super::menu_commands::force_foreground_for_menu(menu_hwnd);
            let mut keep_focus = false;
            if let Ok(menu) = CreatePopupMenu() {
                let header = to_wide("Hidden Tray Icons (None Active)");
                let _ = AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, PCWSTR(header.as_ptr()));
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                super::menu_commands::add_menu_item(menu, 1, "Retry Native Hidden Icons (Win + B)");
                super::menu_commands::add_menu_item(menu, 2, "Open Windows Taskbar Tray Settings...");
                let cx = (request.anchor_rect.left + request.anchor_rect.right) / 2;
                let cy = match request.edge {
                    MacDockEdge::Bottom => request.anchor_rect.top - 4,
                    MacDockEdge::Top => request.anchor_rect.bottom + 4,
                    _ => (request.anchor_rect.top + request.anchor_rect.bottom) / 2,
                };
                let mut monitor_rect = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
                let monitor = MonitorFromPoint(POINT { x: cx, y: cy }, MONITOR_DEFAULTTONEAREST);
                let mut monitor_info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
                if GetMonitorInfoW(monitor, &mut monitor_info).as_bool() {
                    monitor_rect = monitor_info.rcMonitor;
                }
                let command = crate::glass_menu::track_hmenu_as_glass(
                    self.hinst,
                    menu_hwnd,
                    menu,
                    POINT { x: cx, y: cy },
                    request.edge,
                    monitor_rect,
                    theme,
                );
                let _ = DestroyMenu(menu);
                match command {
                    1 => {
                        keep_focus = true;
                        super::retry_hidden_tray_overflow_win_b(self.hinst, notify_hwnd, request.bar_spec, theme);
                    }
                    2 => {
                        keep_focus = true;
                        let verb = to_wide("open");
                        let uri = to_wide("ms-settings:taskbar");
                        let _ = ShellExecuteW(None, PCWSTR(verb.as_ptr()), PCWSTR(uri.as_ptr()),
                            PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
                    }
                    _ => {}
                }
            }
            if !keep_focus {
                super::menu_commands::restore_prev_fg(menu_hwnd, previous_foreground);
            }
        }
        self.top_bar.menu_open = false;
        self.top_bar.mark_dirty_paint();
    }

    pub(crate) fn handle_pane_pointer_up(
        &mut self,
        hwnd: HWND,
        lx: f32,
        ly: f32,
        cfg: &AppConfig,
    ) -> Option<MenuBarPaneReleaseOutcome> {
        let release = self.top_bar.release_pane_pointer(hwnd, lx, ly)?;
        self.render_pane_at_index(release.pane_index, cfg);
        if !release.click_accepted {
            return Some(MenuBarPaneReleaseOutcome::Action(MacDockAction::None));
        }
        let Some(item) = release.clicked else {
            return Some(MenuBarPaneReleaseOutcome::Action(MacDockAction::None));
        };

        if let Some(command) = self.top_bar.host_command_for_item(&item) {
            let action = match command {
                TopBarPaneHostCommand::ShowStartMenu => {
                    send_win_chord(0);
                    MacDockAction::None
                }
                TopBarPaneHostCommand::SwitchTaskView => {
                    send_win_chord(0x09);
                    MacDockAction::None
                }
                TopBarPaneHostCommand::OpenExplorer => {
                    launch_app_path("explorer.exe");
                    MacDockAction::None
                }
                TopBarPaneHostCommand::OpenSettingsDock => MacDockAction::OpenSettingsDock,
                TopBarPaneHostCommand::Search => {
                    self.top_bar.hide_popover();
                    send_win_chord(0x53);
                    MacDockAction::None
                }
            };
            return Some(MenuBarPaneReleaseOutcome::Action(action));
        }

        match item {
            CleanTopBarItem::StartLogo
            | CleanTopBarItem::ActiveApp
            | CleanTopBarItem::MenuFiles
            | CleanTopBarItem::MenuWindows
            | CleanTopBarItem::MenuStudio
            | CleanTopBarItem::Search => {
                unreachable!("simple top-bar commands were handled by TopBarState");
            }
            CleanTopBarItem::MenuDock => {
                let point = self.top_bar.menu_dock_context_request(
                    hwnd,
                    &release,
                    lx,
                    cfg.clean_top_bar_edge.is_bottom(),
                );
                Some(MenuBarPaneReleaseOutcome::ShowEmptyDockMenu(point))
            }
            CleanTopBarItem::HiddenTray => {
                self.top_bar.hide_popover();
                let bar_spec = self.top_bar.hidden_tray_bar_spec(
                    &release,
                    lx,
                    cfg.clean_top_bar_edge.is_bottom(),
                    cfg.top_bar_height_px,
                    cfg.corner_radius,
                );
                Some(MenuBarPaneReleaseOutcome::ToggleHiddenTrayOverflow {
                    pane_hwnd: hwnd,
                    bar_spec,
                })
            }
            CleanTopBarItem::Volume
            | CleanTopBarItem::Wifi
            | CleanTopBarItem::Battery
            | CleanTopBarItem::ControlCenter => {
                if cfg.dock_tray_native_quick_settings {
                    self.top_bar.hide_popover();
                    unsafe {
                        let _ = AllowSetForegroundWindow(ASFW_ANY);
                    }
                    send_win_chord(0x41);
                    return Some(MenuBarPaneReleaseOutcome::Action(MacDockAction::None));
                }
                let popover_kind = match item {
                    CleanTopBarItem::Volume => TopBarPopoverKind::Volume,
                    CleanTopBarItem::Wifi => TopBarPopoverKind::Wifi,
                    CleanTopBarItem::Battery => TopBarPopoverKind::Battery,
                    _ => TopBarPopoverKind::ControlCenter,
                };
                let anchor = self.top_bar.popover_anchor_for_release(&release, lx);
                self.open_or_toggle_popover(
                    popover_kind,
                    anchor.anchor_x,
                    anchor.bar_screen,
                    anchor.monitor_rect,
                    anchor.dpi_u,
                    cfg,
                );
                let action = if item == CleanTopBarItem::Wifi && self.top_bar.popover.visible {
                    MacDockAction::TrayRefreshWifi
                } else {
                    MacDockAction::None
                };
                Some(MenuBarPaneReleaseOutcome::Action(action))
            }
            CleanTopBarItem::Clock => {
                let anchor = self.top_bar.popover_anchor_for_release(&release, lx);
                self.open_or_toggle_popover(
                    TopBarPopoverKind::ClockCalendar,
                    anchor.anchor_x,
                    anchor.bar_screen,
                    anchor.monitor_rect,
                    anchor.dpi_u,
                    cfg,
                );
                Some(MenuBarPaneReleaseOutcome::Action(MacDockAction::None))
            }
        }
    }

    /// Renders the active popover through the shared menu-bar presentation context.
    pub(super) fn render_popover(&mut self, cfg: &AppConfig) {
        self.top_bar.render_popover_surface(
            self.hinst,
            &mut self.graphics,
            &self.monitor_backdrops,
            cfg,
        );
    }

    /// Opens or toggles a popover, keeping window creation and native presentation with MenuBarEngine.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn open_or_toggle_popover(
        &mut self,
        kind: TopBarPopoverKind,
        anchor_x: i32,
        bar_screen: RECT,
        monitor_rect: RECT,
        dpi_u: f32,
        cfg: &AppConfig,
    ) {
        if self.top_bar.close_popover_if_same_kind(kind) {
            return;
        }
        if !self.top_bar.ensure_popover_window(self.hinst) {
            return;
        }
        let window_rect = self.top_bar.prepare_open_popover(
            kind,
            anchor_x,
            bar_screen,
            monitor_rect,
            dpi_u,
            cfg,
        );
        self.render_popover(cfg);
        unsafe {
            let _ = SetWindowPos(
                self.top_bar.popover.hwnd,
                Some(HWND_TOPMOST),
                window_rect.left,
                window_rect.top,
                window_rect.right - window_rect.left,
                window_rect.bottom - window_rect.top,
                SWP_SHOWWINDOW,
            );
            let _ = SetForegroundWindow(self.top_bar.popover.hwnd);
            self.top_bar.popover.backdrop.ensure_behind(self.top_bar.popover.hwnd);
        }
    }

    /// Promotes the current popover to a Control Center page and applies its resize/backdrop update.
    pub(super) fn promote_popover_to_cc_page(
        &mut self,
        page: ControlCenterPage,
        cfg: &AppConfig,
    ) {
        let resize = self.top_bar.prepare_control_center_promotion(page, cfg);
        self.render_popover(cfg);
        if resize.needs_resize && !self.top_bar.popover.hwnd.0.is_null() {
            let rect = resize.window_rect;
            unsafe {
                let _ = SetWindowPos(
                    self.top_bar.popover.hwnd,
                    Some(HWND_TOPMOST),
                    rect.left,
                    rect.top,
                    (rect.right - rect.left).max(16),
                    (rect.bottom - rect.top).max(16),
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
                self.top_bar.popover.backdrop.ensure_behind(self.top_bar.popover.hwnd);
            }
        }
    }

    /// Refreshes the open popover after settings are applied.
    pub(crate) fn refresh_open_popover_for_config(
        &mut self,
        cfg: &AppConfig,
    ) {
        if !self.top_bar.popover.visible {
            return;
        }
        if cfg.dock_tray_native_quick_settings
            && self.top_bar.popover.kind == TopBarPopoverKind::ControlCenter
        {
            self.top_bar.popover.hide();
            return;
        }
        if self.top_bar.popover.kind == TopBarPopoverKind::ControlCenter {
            let page = self.top_bar.popover.cc_page;
            self.promote_popover_to_cc_page(page, cfg);
        } else {
            self.render_popover(cfg);
        }
    }


}


/// Sends a Windows-key chord from the menu-bar engine without exposing keyboard injection to the host.
pub(super) fn send_win_chord(vk_byte: u16) {
    let seq = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_LWIN,
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(0),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk_byte),
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(0),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk_byte),
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_LWIN,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
    ];
    unsafe {
        let _ = SendInput(&seq, size_of::<INPUT>() as i32);
    }
}
