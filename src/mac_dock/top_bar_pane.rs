use super::*;

pub(super) struct TopBarPopoverState {
    pub(super) hwnd: HWND,
    pub(super) surface: DibSurface,
    pub(super) backdrop: LiquidBackdropWindow,
    pub(super) visible: bool,
    pub(super) kind: TopBarPopoverKind,
    pub(super) cc_page: ControlCenterPage,
    pub(super) cc_scroll: usize,
    pub(super) wifi_pass_ssid: Option<String>,
    pub(super) wifi_pass_auth: u8,
    pub(super) wifi_pass_buf: String,
    pub(super) wifi_pass_reveal: bool,
    pub(super) win_rect: RECT,
    pub(super) mon_rect: RECT,
    pub(super) dpi_u: f32,
    pub(super) layout: TopBarPopoverLayout,
    pub(super) hovered: Option<TopBarPopoverHit>,
    pub(super) dragging_vol: bool,
    pub(super) dragging_bright: bool,
    pub(super) tracking_leave: bool,
    pub(super) cal_month_offset: i32,
    pub(super) opened_at: Instant,
}

impl TopBarPopoverState {
    pub(super) fn new() -> Self {
        Self {
            hwnd: HWND::default(),
            surface: DibSurface::new(),
            backdrop: LiquidBackdropWindow::new(),
            visible: false,
            kind: TopBarPopoverKind::ControlCenter,
            cc_page: ControlCenterPage::Main,
            cc_scroll: 0,
            wifi_pass_ssid: None,
            wifi_pass_auth: 1,
            wifi_pass_buf: String::new(),
            wifi_pass_reveal: false,
            win_rect: RECT::default(),
            mon_rect: RECT::default(),
            dpi_u: 1.0,
            layout: layout_top_bar_popover(TopBarPopoverKind::ControlCenter, 1.0),
            hovered: None,
            dragging_vol: false,
            dragging_bright: false,
            tracking_leave: false,
            cal_month_offset: 0,
            opened_at: Instant::now(),
        }
    }

    pub(super) fn ensure_window(&mut self, hinst: HINSTANCE) -> bool {
        if !self.hwnd.0.is_null() && unsafe { IsWindow(Some(self.hwnd)).as_bool() } {
            return true;
        }
        unsafe {
            let Ok(hw) = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                MAC_DOCK_WND_CLASS,
                w!("AutumnTopBarPopover"),
                WS_POPUP,
                0,
                0,
                64,
                64,
                None,
                None,
                Some(hinst),
                None,
            ) else {
                return false;
            };
            if hw.0.is_null() {
                return false;
            }
            self.hwnd = hw;
            self.visible = false;
            true
        }
    }

    pub(super) fn hit_at(&self, lx: f32, ly: f32) -> Option<TopBarPopoverHit> {
        for &(id, r) in &self.layout.hits {
            if lx >= r.left && lx <= r.right && ly >= r.top && ly <= r.bottom {
                return Some(id);
            }
        }
        None
    }

    pub(super) fn track_mouse_leave(&mut self) {
        if self.tracking_leave || self.hwnd.0.is_null() {
            return;
        }
        let mut tme = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: self.hwnd,
            dwHoverTime: 0,
        };
        unsafe {
            if TrackMouseEvent(&mut tme).is_ok() {
                self.tracking_leave = true;
            }
        }
    }

    pub(super) fn update_hover_from_screen_point(&mut self, pt: POINT) -> bool {
        let lx = (pt.x - self.win_rect.left) as f32;
        let ly = (pt.y - self.win_rect.top) as f32;
        let next = self.hit_at(lx, ly);
        if next == self.hovered {
            return false;
        }
        self.hovered = next;
        true
    }

    pub(super) fn clear_pointer_state(&mut self) -> bool {
        self.tracking_leave = false;
        self.dragging_vol = false;
        self.dragging_bright = false;
        self.hovered.take().is_some()
    }

    pub(super) fn press_at(&mut self, lx: f32, ly: f32) -> Option<TopBarPopoverHit> {
        let hit = self.hit_at(lx, ly);
        self.hovered = hit;
        if hit == Some(TopBarPopoverHit::BrightnessTrack) {
            self.dragging_bright = true;
        } else if hit == Some(TopBarPopoverHit::VolumeTrack) {
            self.dragging_vol = true;
        }
        hit
    }

    pub(super) fn take_brightness_drag(&mut self) -> bool {
        let was_dragging = self.dragging_bright;
        self.dragging_bright = false;
        was_dragging
    }

    pub(super) fn take_volume_drag(&mut self) -> bool {
        let was_dragging = self.dragging_vol;
        self.dragging_vol = false;
        was_dragging
    }

    pub(super) fn hide(&mut self) {
        self.backdrop.hide();
        if self.visible && !self.hwnd.0.is_null() {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
        }
        self.visible = false;
        self.cc_page = ControlCenterPage::Main;
        self.cc_scroll = 0;
        self.wifi_pass_ssid = None;
        self.wifi_pass_buf.clear();
        self.wifi_pass_reveal = false;
        self.hovered = None;
        self.dragging_vol = false;
        self.dragging_bright = false;
        self.tracking_leave = false;
    }

    pub(super) fn destroy(&mut self) {
        self.hide();
        self.backdrop.destroy();
        self.surface.release();
        if !self.hwnd.0.is_null() {
            unsafe {
                let _ = DestroyWindow(self.hwnd);
            }
            self.hwnd = HWND::default();
        }
    }
}

pub(super) struct TopBarPaintContext<'a> {
    pub(super) monitor_rect: RECT,
    pub(super) backdrop_bitmap: Option<&'a ID2D1Bitmap>,
    pub(super) backdrop_size: (u32, u32),
}

pub(super) struct TopBarPane {
    pub(super) hwnd: HWND,
    pub(super) shell_hook_registered: bool,
    pub(super) surface: DibSurface,
    pub(super) backdrop: LiquidBackdropWindow,
    pub(super) win_rect: RECT,
    pub(super) last_win_rect: RECT,
    pub(super) monitor_rect: RECT,
    pub(super) is_primary: bool,
    pub(super) dpi_u: f32,
    pub(super) bar_local: D2D_RECT_F,
    pub(super) slots: Vec<CleanTopBarSlot>,
    pub(super) hovered: Option<CleanTopBarItem>,
    pub(super) pressed: Option<CleanTopBarItem>,
    pub(super) tracking_leave: bool,
    pub(super) shown: bool,
    pub(super) dirty: bool,
    pub(super) last_sig: u64,
}

impl TopBarPane {
    pub(super) fn new() -> Self {
        Self {
            hwnd: HWND::default(),
            shell_hook_registered: false,
            surface: DibSurface::new(),
            backdrop: LiquidBackdropWindow::new(),
            win_rect: RECT::default(),
            last_win_rect: RECT::default(),
            monitor_rect: RECT::default(),
            is_primary: false,
            dpi_u: 1.0,
            bar_local: D2D_RECT_F::default(),
            slots: Vec::new(),
            hovered: None,
            pressed: None,
            tracking_leave: false,
            shown: false,
            dirty: true,
            last_sig: 0,
        }
    }

    pub(super) fn ensure_window(
        &mut self,
        hinst: HINSTANCE,
        register_shell_hook: bool,
    ) -> bool {
        if !self.hwnd.0.is_null() && unsafe { IsWindow(Some(self.hwnd)).as_bool() } {
            self.sync_shell_hook_registration(register_shell_hook);
            return true;
        }
        unsafe {
            let Ok(hw) = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                MAC_DOCK_WND_CLASS,
                w!("AutumnCleanTopBar"),
                WS_POPUP,
                self.monitor_rect.left,
                self.monitor_rect.top,
                64,
                32,
                None,
                None,
                Some(hinst),
                None,
            ) else {
                return false;
            };
            if hw.0.is_null() {
                return false;
            }
            self.hwnd = hw;
            self.shown = false;
            self.dirty = true;
        }
        self.sync_shell_hook_registration(register_shell_hook);
        true
    }

    pub(super) fn set_monitor_context(&mut self, monitor_rect: RECT, is_primary: bool) {
        let changed = self.monitor_rect.left != monitor_rect.left
            || self.monitor_rect.top != monitor_rect.top
            || self.monitor_rect.right != monitor_rect.right
            || self.monitor_rect.bottom != monitor_rect.bottom
            || self.is_primary != is_primary;
        if changed {
            self.monitor_rect = monitor_rect;
            self.is_primary = is_primary;
            self.dirty = true;
        }
    }

    pub(super) fn update_dpi(&mut self) {
        let dpi = if self.hwnd.0.is_null() {
            96
        } else {
            unsafe { GetDpiForWindow(self.hwnd).max(96) }
        };
        self.dpi_u = dpi_scale_from_dpi(dpi);
    }

    pub(super) fn sync_shell_hook_registration(&mut self, register: bool) {
        if self.hwnd.0.is_null() || self.shell_hook_registered == register {
            return;
        }
        unsafe {
            if register {
                let _ = RegisterShellHookWindow(self.hwnd);
                self.shell_hook_registered = true;
            } else {
                let _ = DeregisterShellHookWindow(self.hwnd);
                self.shell_hook_registered = false;
            }
        }
    }

    pub(super) fn hide(&mut self) {
        self.backdrop.hide();
        if self.shown && !self.hwnd.0.is_null() {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
        }
        self.shown = false;
        self.last_win_rect = RECT::default();
        self.hovered = None;
        self.pressed = None;
        self.tracking_leave = false;
    }

    pub(super) fn hit_item(&self, lx: f32, ly: f32) -> Option<CleanTopBarItem> {
        for slot in &self.slots {
            if lx >= slot.rect.left
                && lx <= slot.rect.right
                && ly >= slot.rect.top
                && ly <= slot.rect.bottom
            {
                return Some(slot.item);
            }
        }
        None
    }

    pub(super) fn track_mouse_leave(&mut self) {
        if self.tracking_leave || self.hwnd.0.is_null() {
            return;
        }
        let mut tme = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: self.hwnd,
            dwHoverTime: 0,
        };
        unsafe {
            if TrackMouseEvent(&mut tme).is_ok() {
                self.tracking_leave = true;
            }
        }
    }

    pub(super) fn update_hover_from_screen_point(&mut self, pt: POINT) -> bool {
        let lx = (pt.x - self.win_rect.left) as f32;
        let ly = (pt.y - self.win_rect.top) as f32;
        let next = self.hit_item(lx, ly);
        if next == self.hovered {
            return false;
        }
        self.hovered = next;
        self.dirty = true;
        true
    }

    pub(super) fn clear_pointer_state(&mut self) -> bool {
        self.tracking_leave = false;
        let had_pointer_state = self.hovered.take().is_some() || self.pressed.take().is_some();
        if had_pointer_state {
            self.dirty = true;
        }
        had_pointer_state
    }

    pub(super) fn press_at(&mut self, lx: f32, ly: f32) {
        let hit = self.hit_item(lx, ly);
        self.pressed = hit;
        self.hovered = hit;
        self.dirty = true;
    }

    pub(super) fn release_at(
        &mut self,
        lx: f32,
        ly: f32,
    ) -> (Option<CleanTopBarItem>, Option<CleanTopBarItem>) {
        let clicked = self.hit_item(lx, ly);
        let pressed = self.pressed.take();
        self.dirty = true;
        (clicked, pressed)
    }

    pub(super) fn destroy(&mut self) {
        self.backdrop.destroy();
        if !self.hwnd.0.is_null() {
            unsafe {
                if self.shell_hook_registered {
                    let _ = DeregisterShellHookWindow(self.hwnd);
                    self.shell_hook_registered = false;
                }
                let _ = DestroyWindow(self.hwnd);
            }
            self.hwnd = HWND::default();
        }
        self.surface.release();
        self.slots.clear();
        self.shown = false;
        self.hovered = None;
        self.pressed = None;
        self.tracking_leave = false;
        self.last_win_rect = RECT::default();
        self.dirty = true;
        self.last_sig = 0;
    }


    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn paint_surface(
            &self,
            graphics: &SharedGraphicsContext,
            context: &TopBarPaintContext<'_>,
            cw: i32,
            ch: i32,
            info: &CleanTopBarRenderInfo<'_>,
            cfg: &AppConfig,
            pal: &ThemePalette,
            u: f32,
            live_hw_blur: bool,
        ) -> bool {
            let Some(ref rt) = graphics.dc_rt else {
                return false;
            };
            let rc = RECT {
                left: 0,
                top: 0,
                right: cw,
                bottom: ch,
            };
            if rt.BindDC(self.surface.mem_dc, &rc).is_err() {
                return false;
            }
            rt.BeginDraw();
            rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            rt.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }));
    
            let allow_sw_top_backdrop = !live_hw_blur
                && matches!(
                    cfg.surface_mode,
                    crate::config::SurfaceMode::Blur | crate::config::SurfaceMode::Acrylic
                );
            let backdrop_ctx = if allow_sw_top_backdrop {
                context.backdrop_bitmap.map(|bmp| DockBackdropCtx {
                    bmp: bmp.clone(),
                    bmp_w: context.backdrop_size.0.max(1) as f32,
                    bmp_h: context.backdrop_size.1.max(1) as f32,
                    mon_left: context.monitor_rect.left as f32,
                    mon_top: context.monitor_rect.top as f32,
                    mon_w: (context.monitor_rect.right - context.monitor_rect.left).max(1) as f32,
                    mon_h: (context.monitor_rect.bottom - context.monitor_rect.top).max(1) as f32,
                    canvas_left: self.win_rect.left as f32,
                    canvas_top: self.win_rect.top as f32,
                })
            } else {
                None
            };
            let _guard = bind_active_dock_backdrop_full(backdrop_ctx, live_hw_blur, cfg.tint_alpha, 100);
    
            let br_opt = graphics
                .solid_brush
                .clone()
                .or_else(|| rt.CreateSolidColorBrush(&rgba(255, 255, 255, 1.0), None).ok());
            if let (Some(br), Some(tf_b), Some(tf_r)) = (
                br_opt,
                graphics.tf_top_bold.as_ref().or(graphics.tf_tip.as_ref()),
                graphics.tf_top_reg.as_ref().or(graphics.tf_tip.as_ref()),
            ) {
                draw_clean_top_bar(
                    rt,
                    graphics.d2d.as_ref(),
                    &br,
                    tf_b,
                    tf_r,
                    self.bar_local,
                    &self.slots,
                    info,
                    cfg,
                    pal,
                    u,
                );
            }
            rt.EndDraw(None, None).is_ok()
        }


    pub(super) fn render_and_present(
        &mut self,
        hinst: HINSTANCE,
        graphics: &mut SharedGraphicsContext,
        state: &TopBarState,
        backdrop: &mut MonitorBackdropCache,
        cfg: &AppConfig,
    ) {
        let monitor_rect = self.monitor_rect;
        let dpi_u = self.dpi_u;
        if self.hwnd.0.is_null() || !graphics.ensure_graphics() {
            return;
        }
        graphics.ensure_label_text_format(cfg, dpi_u);
        let cw = (self.win_rect.right - self.win_rect.left).max(16);
        let ch = (self.win_rect.bottom - self.win_rect.top).max(16);
        if !self.surface.ensure_size(cw, ch) {
            return;
        }
        graphics.ensure_pane_backdrop(monitor_rect, backdrop, cfg);

        let u = dpi_u;
        let floating = cfg.resolved_clean_top_bar_floating();
        let at_bottom = cfg.clean_top_bar_edge.is_bottom();
        let bar_r = self.bar_local;
        let inset = if floating { 1 } else { 0 };
        let screen_bar = RECT {
            left: self.win_rect.left + bar_r.left.round() as i32 + inset,
            top: self.win_rect.top + bar_r.top.round() as i32 + inset,
            right: (self.win_rect.left + bar_r.right.round() as i32 - inset).max(self.win_rect.left + 8),
            bottom: (self.win_rect.top + bar_r.bottom.round() as i32 - inset).max(self.win_rect.top + 8),
        };
        let abgr = clean_acrylic_tint_abgr_for_cfg(cfg, true, cfg.tint_alpha, 100);
        let live_hw_blur = self.backdrop.sync_pills(
            hinst,
            &mut graphics.liquid_ctx,
            self.hwnd,
            &[AcrylicPillRect {
                screen_rect: screen_bar,
                rounded: floating,
            }],
            abgr,
            true,
        );

        let pal = effective_menu_bar_palette(cfg);
        if graphics.solid_brush.is_none() {
            if let Some(ref rt) = graphics.dc_rt {
                graphics.solid_brush =
                    unsafe { rt.CreateSolidColorBrush(&rgba(255, 255, 255, 1.0), None).ok() };
            }
        }
        let clock_label = format_top_bar_clock(cfg);
        let fg_app = state.app_name();
        let net_is_wifi = !state.tray_wifi_name.eq_ignore_ascii_case("ethernet");
        let info = CleanTopBarRenderInfo {
            fg_app_name: &fg_app,
            clock_label: &clock_label,
            vol_pct: state.tray_vol_pct,
            vol_muted: state.tray_vol_muted,
            net_connected: state.tray_wifi_on,
            net_wifi: net_is_wifi,
            net_strength: state.tray_wifi_signal,
            bat_pct: state.tray_bat_pct,
            bat_charging: state.tray_bat_charging,
            bat_saver: state.tray_bat_saver,
            hovered: self.hovered,
            pressed: self.pressed,
            floating,
            at_bottom,
        };

        let paint_context = TopBarPaintContext {
            monitor_rect: monitor_rect,
            backdrop_bitmap: backdrop.bitmap.as_ref(),
            backdrop_size: backdrop.size,
        };
        let ok = unsafe {
            self.paint_surface(
                graphics,
                &paint_context,
                cw,
                ch,
                &info,
                cfg,
                &pal,
                u,
                live_hw_blur,
            )
        };
        if !ok {
            return;
        }
        unsafe {
            let dst_pt = POINT {
                x: self.win_rect.left,
                y: self.win_rect.top,
            };
            let size = SIZE { cx: cw, cy: ch };
            let src_pt = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let _ = UpdateLayeredWindow(
                self.hwnd,
                None,
                Some(&dst_pt),
                Some(&size),
                Some(self.surface.mem_dc),
                Some(&src_pt),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
            // CRITICAL: Only invoke SetWindowPos when newly shown or resized/moved!
            // Avoiding SetWindowPos on normal text/hover repaints eliminates app-switch DWM stalls.
            if !self.shown || self.last_win_rect != self.win_rect {
                let _ = SetWindowPos(
                    self.hwnd,
                    Some(HWND_TOPMOST),
                    self.win_rect.left,
                    self.win_rect.top,
                    cw,
                    ch,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
                self.shown = true;
                self.last_win_rect = self.win_rect;
                if live_hw_blur {
                    self.backdrop.ensure_behind(self.hwnd);
                }
            }
        }
    }
}

pub(super) struct TopBarState {
    pub(super) panes: Vec<TopBarPane>,
    pub(super) popover: TopBarPopoverState,

    // Live Windows system status consumed by the top bar and Control Center.
    pub(super) tray_vol_pct: u8,
    pub(super) tray_vol_muted: bool,
    pub(super) tray_wifi_on: bool,
    pub(super) tray_wifi_name: String,
    pub(super) tray_wifi_signal: u8,
    pub(super) tray_bt_on: bool,
    pub(super) tray_bt_sub: String,
    pub(super) tray_hot_on: bool,
    pub(super) tray_air_on: bool,
    pub(super) tray_night_on: bool,
    pub(super) tray_near_on: bool,
    pub(super) tray_cap_on: bool,
    pub(super) tray_bright_pct: u8,
    pub(super) tray_wifi_networks: Vec<WifiNetworkItem>,
    pub(super) tray_wifi_status_msg: String,
    pub(super) tray_bt_devices: Vec<BtDeviceItem>,
    pub(super) tray_bt_status_msg: String,
    pub(super) tray_project_topology: ProjectTopology,
    pub(super) tray_audio_outputs: Vec<AudioOutputDevice>,
    pub(super) tray_bat_pct: Option<u8>,
    pub(super) tray_bat_charging: bool,
    pub(super) tray_bat_saver: bool,
    pub(super) tray_snapshot_inited: bool,
    pub(super) tray_bat_inited: bool,
    pub(super) tray_anim: TrayAnimState,
    pub(super) vol_osd_until: Option<Instant>,
    pub(super) wheel_accum: i32,
    pub(super) wheel_last_at: Option<Instant>,
    pub(super) fg_app_title: String,
    pub(super) fg_full_title: String,
    pub(super) media_title: String,
    pub(super) media_artist: String,
    pub(super) media_playing: bool,
    pub(super) menu_open: bool,
    pub(super) active_menu_target: (HWND, RECT),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TopBarRenderTarget {
    Popover,
    Pane(usize),
}

#[derive(Debug)]
pub(super) struct TopBarPointerMoveResult {
    pub(super) render_target: Option<TopBarRenderTarget>,
    pub(super) action: MacDockAction,
    pub(super) mark_all_dirty: bool,
}

#[derive(Debug)]
pub(super) struct TopBarPopoverInputResult {
    pub(super) render: bool,
    pub(super) action: MacDockAction,
}

#[derive(Debug)]
pub(super) struct TopBarPopoverClickResult {
    pub(super) action: MacDockAction,
    pub(super) render_popover: bool,
    pub(super) mark_all_dirty: bool,
    pub(super) focus_popover: bool,
}

#[derive(Debug)]
pub(super) struct TopBarWheelResult {
    pub(super) render_popover: bool,
    pub(super) action: MacDockAction,
    pub(super) mark_all_dirty: bool,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct TopBarContextMenuRequest {
    pub(super) point: POINT,
    pub(super) open_start_menu: bool,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct TopBarPopoverAnchor {
    pub(super) anchor_x: i32,
    pub(super) bar_screen: RECT,
    pub(super) monitor_rect: RECT,
    pub(super) dpi_u: f32,
}

#[derive(Debug)]
pub(super) struct TopBarPointerReleaseResult {
    pub(super) action: MacDockAction,
    pub(super) mark_all_dirty: bool,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct TopBarPaneReleaseContext {
    pub(super) pane_index: usize,
    pub(super) clicked: Option<CleanTopBarItem>,
    pub(super) click_accepted: bool,
    pub(super) monitor_rect: RECT,
    pub(super) window_rect: RECT,
    pub(super) bar_local: D2D_RECT_F,
    pub(super) slot_rect: Option<D2D_RECT_F>,
    pub(super) dpi_u: f32,
}

#[derive(Debug)]
pub(super) struct TopBarPopoverNavigation {
    pub(super) page: ControlCenterPage,
    pub(super) action: MacDockAction,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct TopBarPopoverResize {
    pub(super) window_rect: RECT,
    pub(super) needs_resize: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TopBarPopoverHostCommand {
    OpenBluetoothSettings,
    ScanCastSystem,
    OpenDisplaySettings,
    OpenPowerSettings,
    OpenWindowsSettings,
    OpenSoundSettings,
    OpenWifiSettings,
    OpenNotifications,
}

#[derive(Debug)]
pub(super) enum TopBarPopoverClickRoute {
    State(TopBarPopoverClickResult),
    Navigation(TopBarPopoverNavigation),
    HostCommand(TopBarPopoverHostCommand),
    Action(MacDockAction),
    Unhandled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TopBarPaneHostCommand {
    ShowStartMenu,
    SwitchTaskView,
    OpenExplorer,
    OpenSettingsDock,
    Search,
}

impl TopBarState {
    pub(super) fn new() -> Self {
        Self {
            panes: Vec::new(),
            popover: TopBarPopoverState::new(),
            tray_vol_pct: 50,
            tray_vol_muted: false,
            tray_wifi_on: true,
            tray_wifi_name: "Wi-Fi".to_string(),
            tray_wifi_signal: 85,
            tray_bt_on: true,
            tray_bt_sub: "Devices".to_string(),
            tray_hot_on: false,
            tray_air_on: false,
            tray_night_on: false,
            tray_near_on: false,
            tray_cap_on: false,
            tray_bright_pct: 75,
            tray_wifi_networks: Vec::new(),
            tray_wifi_status_msg: String::new(),
            tray_bt_devices: Vec::new(),
            tray_bt_status_msg: String::new(),
            tray_project_topology: ProjectTopology::PcOnly,
            tray_audio_outputs: Vec::new(),
            tray_bat_pct: None,
            tray_bat_charging: false,
            tray_bat_saver: false,
            tray_snapshot_inited: false,
            tray_bat_inited: false,
            tray_anim: TrayAnimState::default(),
            vol_osd_until: None,
            wheel_accum: 0,
            wheel_last_at: None,
            fg_app_title: "Desktop".to_string(),
            fg_full_title: "Desktop".to_string(),
            media_title: String::new(),
            media_artist: String::new(),
            media_playing: false,
            menu_open: false,
            active_menu_target: (
                HWND::default(),
                RECT { left: 0, top: 0, right: 1920, bottom: 1200 },
            ),
        }
    }


    pub(super) fn mark_dirty_paint(&mut self) {
        for pane in &mut self.panes {
            pane.dirty = true;
        }
    }

    /// Applies the latest Windows Quick Settings/system-status snapshot.
    /// Returns (visible-status-changed, Control-Center-content-changed).
    pub(super) fn apply_cc_snapshot(&mut self, cc: &CcSnapshot) -> (bool, bool) {
        let osd_active = self
            .vol_osd_until
            .map(|t| t > Instant::now())
            .unwrap_or(false);
        let prev_vol = self.tray_vol_pct;
        let prev_muted = self.tray_vol_muted;
        let prev_wifi = self.tray_wifi_on;
        let prev_sig = self.tray_wifi_signal;
        let next_pct = if osd_active { self.tray_vol_pct } else { cc.vol_pct };
        let vol_changed = prev_vol != next_pct || prev_muted != cc.vol_muted;
        let net_changed = prev_wifi != cc.wifi_on
            || self.tray_wifi_name != cc.wifi_name
            || (prev_sig as i16 - cc.wifi_signal as i16).abs() >= 12;
        let next_bright = if self.popover.dragging_bright {
            self.tray_bright_pct
        } else {
            cc.bright_pct
        };
        let qs_changed = self.tray_bt_on != cc.bt_on
            || self.tray_bt_sub != cc.bt_sub
            || self.tray_hot_on != cc.hot_on
            || self.tray_air_on != cc.air_on
            || self.tray_night_on != cc.night_on
            || self.tray_near_on != cc.near_on
            || self.tray_cap_on != cc.cap_on
            || self.tray_bright_pct != next_bright
            || self.tray_wifi_networks != cc.wifi_networks
            || self.tray_wifi_status_msg != cc.wifi_status_msg
            || self.tray_bt_devices != cc.bt_devices
            || self.tray_bt_status_msg != cc.bt_status_msg
            || self.tray_project_topology != cc.project_topology
            || self.tray_audio_outputs != cc.audio_outputs;
        let changed = vol_changed
            || net_changed
            || self.tray_wifi_signal != cc.wifi_signal
            || self.tray_bat_saver != cc.saver_on;

        self.tray_vol_pct = next_pct;
        self.tray_vol_muted = cc.vol_muted;
        self.tray_wifi_on = cc.wifi_on;
        self.tray_wifi_name = cc.wifi_name.clone();
        self.tray_wifi_signal = cc.wifi_signal;
        self.tray_bt_on = cc.bt_on;
        self.tray_bt_sub = cc.bt_sub.clone();
        self.tray_hot_on = cc.hot_on;
        self.tray_air_on = cc.air_on;
        self.tray_night_on = cc.night_on;
        self.tray_near_on = cc.near_on;
        self.tray_cap_on = cc.cap_on;
        self.tray_bright_pct = next_bright;
        self.tray_wifi_networks = cc.wifi_networks.clone();
        self.tray_wifi_status_msg = cc.wifi_status_msg.clone();
        self.tray_bt_devices = cc.bt_devices.clone();
        self.tray_bt_status_msg = cc.bt_status_msg.clone();
        self.tray_project_topology = cc.project_topology;
        self.tray_audio_outputs = cc.audio_outputs.clone();
        self.tray_bat_saver = cc.saver_on;

        if !self.tray_snapshot_inited {
            self.tray_snapshot_inited = true;
            self.tray_anim.seed_volume(self.tray_vol_pct, self.tray_vol_muted);
            self.tray_anim.seed_net(self.tray_wifi_on, self.tray_wifi_signal);
        } else {
            if vol_changed {
                self.tray_anim.on_volume_change(
                    prev_vol,
                    self.tray_vol_pct,
                    prev_muted,
                    self.tray_vol_muted,
                    true,
                );
            }
            if net_changed || self.tray_wifi_signal != prev_sig {
                self.tray_anim.on_net_change(
                    self.tray_wifi_on,
                    self.tray_wifi_signal,
                    net_changed,
                );
            }
        }
        (changed, qs_changed)
    }

    /// Updates the top-bar audio visualizer envelope and reports whether it needs repainting.
    pub(super) fn apply_audio_bands(&mut self, raw_bands: &[f32; 12]) -> bool {
        let had = self.tray_anim.has_audio_vu_energy();
        let raw_active = raw_bands.iter().any(|&v| v.is_finite() && v > 0.008);
        self.tray_anim.update_audio_vu(raw_bands);
        had || raw_active || self.tray_anim.has_audio_vu_energy()
    }

    pub(super) fn apply_media_status(&mut self, title: &str, artist: &str, is_playing: bool) -> bool {
        let title = title.trim();
        let artist = artist.trim();
        if self.media_title == title
            && self.media_artist == artist
            && self.media_playing == is_playing
        {
            return false;
        }
        self.media_title = title.to_string();
        self.media_artist = artist.to_string();
        self.media_playing = is_playing;
        true
    }

    pub(super) fn pane_idx_for_hwnd(&self, hwnd: HWND) -> Option<usize> {
        if hwnd.0.is_null() {
            return None;
        }
        self.panes.iter().position(|pane| pane.hwnd == hwnd)
    }

    pub(super) fn owns_hwnd(&self, hwnd: HWND) -> bool {
        !hwnd.0.is_null()
            && (hwnd == self.popover.hwnd || self.panes.iter().any(|pane| pane.hwnd == hwnd))
    }

    pub(super) fn popover_hwnd(&self) -> HWND {
        self.popover.hwnd
    }

    pub(super) fn ensure_popover_window(&mut self, hinst: HINSTANCE) -> bool {
        self.popover.ensure_window(hinst)
    }

    /// Hides the popover when the requested kind is already open.
    /// The compact Wi-Fi tile is also a toggle for its expanded Wi-Fi page.
    pub(super) fn close_popover_if_same_kind(&mut self, kind: TopBarPopoverKind) -> bool {
        let same_wifi_subpage = kind == TopBarPopoverKind::Wifi
            && self.popover.kind == TopBarPopoverKind::ControlCenter
            && self.popover.cc_page == ControlCenterPage::Wifi;
        if self.popover.visible && (self.popover.kind == kind || same_wifi_subpage) {
            self.popover.hide();
            return true;
        }
        false
    }

    /// Prepares local popover geometry/layout/state and returns the rectangle the host presents.
    /// HWND creation, painting and SetWindowPos remain host responsibilities.
    pub(super) fn prepare_open_popover(
        &mut self,
        kind: TopBarPopoverKind,
        anchor_x: i32,
        bar_screen: RECT,
        mon_rect: RECT,
        dpi_u: f32,
        cfg: &AppConfig,
    ) -> RECT {
        let qs_vis = QuickSettingsVis::from_cfg(cfg);
        let (cw_dip, ch_dip, pad_dip) =
            top_bar_popover_dims_cfg(kind, ControlCenterPage::Main, qs_vis);
        let cw = (cw_dip * dpi_u).round() as i32;
        let ch = (ch_dip * dpi_u).round() as i32;
        let pad_px = (pad_dip * dpi_u).round() as i32;
        let gap = (4.0 * dpi_u).round() as i32;
        let min_l = mon_rect.left + 4;
        let max_l = (mon_rect.right - cw - 4).max(min_l);
        let left = (anchor_x - cw / 2).clamp(min_l, max_l);
        let top = if cfg.clean_top_bar_edge.is_bottom() {
            (bar_screen.top - ch + pad_px - gap).max(mon_rect.top + 4)
        } else {
            (bar_screen.bottom - pad_px + gap)
                .min((mon_rect.bottom - ch - 4).max(mon_rect.top))
        };
        self.popover.kind = kind;
        self.popover.cc_page = ControlCenterPage::Main;
        self.popover.cc_scroll = 0;
        self.popover.wifi_pass_ssid = None;
        self.popover.wifi_pass_buf.clear();
        self.popover.wifi_pass_reveal = false;
        self.popover.mon_rect = mon_rect;
        self.popover.dpi_u = dpi_u;
        self.popover.win_rect = RECT {
            left,
            top,
            right: left + cw,
            bottom: top + ch,
        };
        self.popover.layout = layout_top_bar_popover_page_cfg(
            kind,
            ControlCenterPage::Main,
            qs_vis,
            false,
            true,
            0,
            dpi_u,
        );
        self.popover.hovered = None;
        self.popover.dragging_vol = false;
        self.popover.dragging_bright = false;
        if kind == TopBarPopoverKind::ClockCalendar {
            self.popover.cal_month_offset = 0;
        }
        self.popover.opened_at = Instant::now();
        self.popover.visible = true;
        self.popover.win_rect
    }

    pub(super) fn hide_popover(&mut self) {
        self.popover.hide();
    }

    pub(super) fn handle_window_deactivate(&mut self, hwnd: HWND) {
        if !hwnd.0.is_null() && hwnd == self.popover.hwnd && self.popover.visible {
            // Brief grace window right after open prevents immediate flicker.
            if self.popover.opened_at.elapsed() >= Duration::from_millis(120) {
                self.popover.hide();
            }
        }
    }

    pub(super) fn is_control_center_popover_open(&self) -> bool {
        self.popover.visible && self.popover.kind == TopBarPopoverKind::ControlCenter
    }

 
    pub(super) fn app_name(&self) -> String {
        let raw = self.fg_full_title.trim();
        let base = raw.split(" - ").next().unwrap_or(raw).trim();
        if base.is_empty() {
            "Desktop".to_string()
        } else {
            truncate_title(base, 20)
        }
    }

    pub(super) fn menu_hwnd(&self, fallback: HWND) -> HWND {
        if !self.active_menu_target.0.0.is_null() {
            self.active_menu_target.0
        } else {
            fallback
        }
    }

    pub(super) fn menu_mon_rect(&self, fallback: RECT) -> RECT {
        if self.active_menu_target.1.right > self.active_menu_target.1.left {
            self.active_menu_target.1
        } else {
            fallback
        }
    }

    pub(super) fn should_hide_for_apps(
        &self,
        top_bar: &TopBarPane,
        monitor_rect: RECT,
        cfg: &AppConfig,
        bar_h_px: i32,
        pt: POINT,
        got_cursor: bool,
    ) -> bool {
        if cfg.game_mode_pause && is_fullscreen_game_on_monitor(monitor_rect) {
            return true;
        }
        if self.menu_open || self.popover.visible || is_tray_overflow_active() {
            return false;
        }
        let fg = unsafe { GetForegroundWindow() };
        if fg.0.is_null() || unsafe { !IsWindowVisible(fg).as_bool() || IsIconic(fg).as_bool() } {
            return false;
        }
        let mut fg_pid = 0u32;
        unsafe {
            let _ = GetWindowThreadProcessId(fg, Some(&mut fg_pid));
        }
        if fg_pid == unsafe { GetCurrentProcessId() } {
            // Keep bar visible while interacting with AutumnBar and its own menus.
            return false;
        }
        let mut cls_buf = [0u16; 64];
        let clen = unsafe { GetClassNameW(fg, &mut cls_buf) }.max(0) as usize;
        let cls = String::from_utf16_lossy(&cls_buf[..clen]);
        if matches!(
            cls.as_str(),
            "Progman"
                | "WorkerW"
                | "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "NotifyIconOverflowWindow"
                | "TopLevelWindowForOverflowXamlIsland"
        ) {
            return false;
        }
        let mut vis_rc = RECT::default();
        let got_vis = unsafe {
            DwmGetWindowAttribute(
                fg,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                (&mut vis_rc as *mut RECT) as *mut _,
                size_of::<RECT>() as u32,
            )
            .is_ok()
        };
        if !got_vis && unsafe { GetWindowRect(fg, &mut vis_rc).is_err() } {
            return false;
        }
        let mon = monitor_rect;
        let overlap_w = vis_rc.right.min(mon.right) - vis_rc.left.max(mon.left);
        let overlap_h = vis_rc.bottom.min(mon.bottom) - vis_rc.top.max(mon.top);
        if overlap_w < 80 || overlap_h < 60 {
            return false;
        }
        if cfg.clean_top_bar_desktop_only {
            return true;
        }
        // Smart title-bar dodge keeps close/maximize/search controls from sitting behind the bar.
        let at_bot = cfg.clean_top_bar_edge.is_bottom();
        let traps_titlebar = if at_bot {
            vis_rc.bottom > mon.bottom - bar_h_px + 4 && vis_rc.bottom <= mon.bottom + 16
        } else {
            vis_rc.top >= mon.top - 16 && vis_rc.top < mon.top + bar_h_px - 4
        };
        if traps_titlebar {
            let cursor_in_bar = got_cursor
                && top_bar.shown
                && pt.x >= top_bar.win_rect.left
                && pt.x <= top_bar.win_rect.right
                && pt.y >= top_bar.win_rect.top
                && pt.y <= top_bar.win_rect.bottom
                && top_bar.hovered.is_some();
            if !cursor_in_bar {
                return true;
            }
        }
        false
    }
    /// Resolves non-client hit-test regions for top-bar and popover HWNDs.
    /// The policy belongs to the top-bar state, not the legacy dock engine.
    pub(super) fn handle_nchittest(&self, hwnd: HWND, sx: i32, sy: i32) -> LRESULT {
        if !hwnd.0.is_null() && hwnd == self.popover.hwnd {
            if !self.popover.visible {
                return LRESULT(-1);
            }
            let lx = (sx - self.popover.win_rect.left) as f32;
            let ly = (sy - self.popover.win_rect.top) as f32;
            let pr = self.popover.layout.panel_r;
            if lx >= pr.left && lx <= pr.right && ly >= pr.top && ly <= pr.bottom {
                return LRESULT(1);
            }
            return LRESULT(-1);
        }
        if let Some(pi) = self.pane_idx_for_hwnd(hwnd) {
            let top_bar = &self.panes[pi];
            if !top_bar.shown {
                return LRESULT(-1);
            }
            let lx = (sx - top_bar.win_rect.left) as f32;
            let ly = (sy - top_bar.win_rect.top) as f32;
            let br = top_bar.bar_local;
            if lx >= br.left && lx <= br.right && ly >= br.top && ly <= br.bottom {
                return LRESULT(1); // HTCLIENT
            }
            return LRESULT(-1); // HTTRANSPARENT on floating shadow margin
        }
        LRESULT(-1)
    }

    /// Chooses the cursor from the current top-bar/popover interaction state.
    pub(super) fn handle_set_cursor(&self, hwnd: HWND) -> LRESULT {
        if !hwnd.0.is_null() && hwnd == self.popover.hwnd {
            let cur = if self.popover.hovered.is_some()
                || self.popover.dragging_vol
                || self.popover.dragging_bright
            {
                IDC_HAND
            } else {
                IDC_ARROW
            };
            unsafe {
                let _ = SetCursor(LoadCursorW(None, cur).ok());
            }
            return LRESULT(1);
        }
        if let Some(pi) = self.pane_idx_for_hwnd(hwnd) {
            let hovered = self.panes[pi].hovered.is_some();
            unsafe {
                let cur = if hovered { IDC_HAND } else { IDC_ARROW };
                let _ = SetCursor(LoadCursorW(None, cur).ok());
            }
            return LRESULT(1);
        }
        LRESULT(1)
    }

    /// Clears pointer state for an owned top-bar or popover HWND and returns
    /// the surface that needs repainting, if its visual state actually changed.
    pub(super) fn clear_pointer_state_for_hwnd(
        &mut self,
        hwnd: HWND,
    ) -> Option<TopBarRenderTarget> {
        if !hwnd.0.is_null() && hwnd == self.popover.hwnd {
            return self
                .popover
                .clear_pointer_state()
                .then_some(TopBarRenderTarget::Popover);
        }
        let pi = self.pane_idx_for_hwnd(hwnd)?;
        self.panes[pi]
            .clear_pointer_state()
            .then_some(TopBarRenderTarget::Pane(pi))
    }

    /// Applies a pointer-down to the owning top-bar surface.
    /// Rendering stays with the host because it borrows shared graphics resources.
    pub(super) fn press_pointer(
        &mut self,
        hwnd: HWND,
        lx: f32,
        ly: f32,
    ) -> Option<TopBarRenderTarget> {
        if !hwnd.0.is_null() && hwnd == self.popover.hwnd {
            let hit = self.popover.press_at(lx, ly);
            match hit {
                Some(TopBarPopoverHit::BrightnessTrack) => {
                    let tr = self.popover.layout.bright_track_r;
                    let width = (tr.right - tr.left).max(8.0);
                    self.tray_bright_pct =
                        (((lx - tr.left) / width).clamp(0.0, 1.0) * 100.0).round() as u8;
                    return Some(TopBarRenderTarget::Popover);
                }
                Some(TopBarPopoverHit::VolumeTrack) => {
                    let tr = self.popover.layout.vol_track_r;
                    let width = (tr.right - tr.left).max(8.0);
                    let pct = (((lx - tr.left) / width).clamp(0.0, 1.0) * 100.0).round() as u8;
                    self.tray_vol_pct = pct;
                    if pct > 0 {
                        self.tray_vol_muted = false;
                    }
                    return Some(TopBarRenderTarget::Popover);
                }
                _ => return None,
            }
        }
        let pi = self.pane_idx_for_hwnd(hwnd)?;
        self.panes[pi].press_at(lx, ly);
        Some(TopBarRenderTarget::Pane(pi))
    }


    /// Registers mouse-leave tracking for a top-bar or popover HWND.
    /// Returns false when the HWND does not belong to this state.
    pub(super) fn track_mouse_leave_for_hwnd(&mut self, hwnd: HWND) -> bool {
        if hwnd.0.is_null() {
            return false;
        }
        if hwnd == self.popover.hwnd {
            self.popover.track_mouse_leave();
            return true;
        }
        if let Some(pi) = self.pane_idx_for_hwnd(hwnd) {
            self.panes[pi].track_mouse_leave();
            return true;
        }
        false
    }

    /// Applies pointer movement to hover/slider state without taking ownership
    /// of painting or the outer Win32 message loop.
    pub(super) fn update_pointer_from_cursor(
        &mut self,
        hwnd: HWND,
        cursor: Option<POINT>,
    ) -> TopBarPointerMoveResult {
        let idle = || TopBarPointerMoveResult {
            render_target: None,
            action: MacDockAction::None,
            mark_all_dirty: false,
        };
        if !hwnd.0.is_null() && hwnd == self.popover.hwnd {
            let Some(pt) = cursor else {
                return idle();
            };
            let lx = (pt.x - self.popover.win_rect.left) as f32;
            if self.popover.dragging_bright {
                let track = self.popover.layout.bright_track_r;
                let width = (track.right - track.left).max(8.0);
                let pct = ((((lx - track.left) / width).clamp(0.0, 1.0)) * 100.0).round() as u8;
                if pct != self.tray_bright_pct {
                    self.tray_bright_pct = pct;
                    return TopBarPointerMoveResult {
                        render_target: Some(TopBarRenderTarget::Popover),
                        action: MacDockAction::TraySetBrightness(pct),
                        mark_all_dirty: false,
                    };
                }
                return idle();
            }
            if self.popover.dragging_vol {
                let track = self.popover.layout.vol_track_r;
                let width = (track.right - track.left).max(8.0);
                let pct = ((((lx - track.left) / width).clamp(0.0, 1.0)) * 100.0).round() as u8;
                if pct != self.tray_vol_pct || self.tray_vol_muted {
                    self.tray_vol_pct = pct;
                    if pct > 0 {
                        self.tray_vol_muted = false;
                    }
                    return TopBarPointerMoveResult {
                        render_target: Some(TopBarRenderTarget::Popover),
                        action: MacDockAction::TraySetVolume(pct),
                        // The combined legacy renderer may still display the shared tray snapshot.
                        mark_all_dirty: true,
                    };
                }
                return idle();
            }
            if self.popover.update_hover_from_screen_point(pt) {
                return TopBarPointerMoveResult {
                    render_target: Some(TopBarRenderTarget::Popover),
                    action: MacDockAction::None,
                    mark_all_dirty: false,
                };
            }
            return idle();
        }
        let Some(pi) = self.pane_idx_for_hwnd(hwnd) else {
            return idle();
        };
        if let Some(pt) = cursor {
            if self.panes[pi].update_hover_from_screen_point(pt) {
                return TopBarPointerMoveResult {
                    render_target: Some(TopBarRenderTarget::Pane(pi)),
                    action: MacDockAction::None,
                    mark_all_dirty: false,
                };
            }
        }
        idle()
    }
    /// Processes popover keyboard input and reports whether the popover needs repainting.
    pub(super) fn handle_popover_keydown(
        &mut self,
        hwnd: HWND,
        vk: u16,
    ) -> TopBarPopoverInputResult {
        let mut result = TopBarPopoverInputResult {
            render: false,
            action: MacDockAction::None,
        };
        if hwnd.0.is_null() || hwnd != self.popover.hwnd || !self.popover.visible {
            if vk == 0x1B {
                self.hide_popover();
            }
            return result;
        }
        match vk {
            0x1B => {
                // Escape cancels password entry first, then returns to the Control Center main page,
                // and only then closes the popover.
                if self.popover.wifi_pass_ssid.is_some() {
                    self.popover.wifi_pass_ssid = None;
                    self.popover.wifi_pass_buf.clear();
                    self.popover.wifi_pass_reveal = false;
                    result.render = true;
                } else if self.popover.kind == TopBarPopoverKind::ControlCenter
                    && self.popover.cc_page != ControlCenterPage::Main
                {
                    self.popover.cc_page = ControlCenterPage::Main;
                    self.popover.cc_scroll = 0;
                    self.popover.hovered = None;
                    result.render = true;
                } else {
                    self.hide_popover();
                }
            }
            0x0D => {
                if self.popover.wifi_pass_ssid.is_some() {
                    let (action, render) = self.submit_wifi_password_connect();
                    result.action = action;
                    result.render = render;
                }
            }
            0x08 => {
                if self.popover.wifi_pass_ssid.is_some()
                    && self.popover.wifi_pass_buf.pop().is_some()
                {
                    result.render = true;
                }
            }
            _ => {}
        }
        result
    }

    /// Appends one printable character to the active Wi-Fi password field.
    pub(super) fn handle_popover_char(&mut self, hwnd: HWND, ch_code: u32) -> bool {
        if hwnd.0.is_null()
            || hwnd != self.popover.hwnd
            || !self.popover.visible
            || self.popover.wifi_pass_ssid.is_none()
        {
            return false;
        }
        if let Some(ch) = char::from_u32(ch_code) {
            if !ch.is_control() && self.popover.wifi_pass_buf.chars().count() < 63 {
                self.popover.wifi_pass_buf.push(ch);
                return true;
            }
        }
        false
    }

    fn submit_wifi_password_connect(&mut self) -> (MacDockAction, bool) {
        let Some(ssid) = self.popover.wifi_pass_ssid.take() else {
            return (MacDockAction::None, false);
        };
        let pw = std::mem::take(&mut self.popover.wifi_pass_buf);
        let auth_kind = self.popover.wifi_pass_auth;
        self.popover.wifi_pass_reveal = false;
        if pw.trim().is_empty() {
            self.tray_wifi_status_msg = "Enter a password to connect".to_string();
            self.popover.wifi_pass_ssid = Some(ssid);
            return (MacDockAction::None, true);
        }
        self.tray_wifi_status_msg = format!("Connecting to {}…", ssid);
        (
            MacDockAction::TrayConnectWifi {
                ssid,
                profile_name: String::new(),
                password: Some(pw),
                auth_kind,
            },
            true,
        )
    }


    /// Handles scroll gestures over the Control Center and the top-bar volume control.
    /// Returns host-side repaint/invalidation requests separately from the state transition.
    pub(super) fn handle_mouse_wheel(
        &mut self,
        hwnd: HWND,
        delta: i16,
        cfg: &AppConfig,
    ) -> TopBarWheelResult {
        let mut result = TopBarWheelResult {
            render_popover: false,
            action: MacDockAction::None,
            mark_all_dirty: false,
        };
        if !hwnd.0.is_null() && hwnd == self.popover.hwnd && self.popover.visible {
            if self.popover.kind == TopBarPopoverKind::ControlCenter {
                let (total, page_cap) = match self.popover.cc_page {
                    ControlCenterPage::Wifi => (
                        self.tray_wifi_networks.len(),
                        if self.popover.wifi_pass_ssid.is_some() { 4 } else { 6 },
                    ),
                    ControlCenterPage::Bluetooth => (self.tray_bt_devices.len(), 6),
                    ControlCenterPage::Audio => (self.tray_audio_outputs.len(), 5),
                    _ => (0, 6),
                };
                if total > page_cap {
                    let max_scroll = total.saturating_sub(page_cap);
                    let next = if delta < 0 {
                        (self.popover.cc_scroll + 1).min(max_scroll)
                    } else {
                        self.popover.cc_scroll.saturating_sub(1)
                    };
                    if next != self.popover.cc_scroll {
                        self.popover.cc_scroll = next;
                        result.render_popover = true;
                    }
                }
            }
            return result;
        }
        if let Some(pi) = self.pane_idx_for_hwnd(hwnd) {
            if !self.panes[pi].shown {
                return result;
            }
            let now = Instant::now();
            let stale = self
                .wheel_last_at
                .map(|t| now.duration_since(t) > Duration::from_millis(450))
                .unwrap_or(true);
            let d = delta as i32;
            if stale || (self.wheel_accum != 0 && self.wheel_accum.signum() != d.signum()) {
                self.wheel_accum = 0;
            }
            self.wheel_last_at = Some(now);
            self.wheel_accum = (self.wheel_accum + d).clamp(-360, 360);
            if self.wheel_accum.abs() < 120 {
                return result;
            }
            let notches = (self.wheel_accum / 120).clamp(-2, 2);
            self.wheel_accum %= 120;
            let unit = cfg.w_tray.wheel_step_pct.clamp(1, 10) as i32;
            let prev_v = self.tray_vol_pct;
            let prev_m = self.tray_vol_muted;
            let next_v = (self.tray_vol_pct as i32 + notches * unit).clamp(0, 100) as u8;
            self.tray_vol_pct = next_v;
            if next_v > 0 {
                self.tray_vol_muted = false;
            }
            self.tray_anim.on_volume_change(
                prev_v,
                next_v,
                prev_m,
                self.tray_vol_muted,
                cfg.w_tray.show_osd_on_scroll,
            );
            result.action = MacDockAction::TraySetVolume(next_v);
            result.mark_all_dirty = true;
        }
        result
    }


    /// Resolves the context-menu target and screen anchor for a top-bar right-click.
    /// The host remains responsible for opening the existing native menu.
    pub(super) fn context_menu_request(
        &mut self,
        hwnd: HWND,
        lx: f32,
        ly: f32,
        cfg: &AppConfig,
    ) -> Option<TopBarContextMenuRequest> {
        let pi = self.pane_idx_for_hwnd(hwnd)?;
        let (monitor_rect, window_rect, bar_local, hit_item) = {
            let pane = &self.panes[pi];
            (
                pane.monitor_rect,
                pane.win_rect,
                pane.bar_local,
                pane.hit_item(lx, ly),
            )
        };
        self.active_menu_target = (hwnd, monitor_rect);
        let point = POINT {
            x: window_rect.left + lx.round() as i32,
            y: if cfg.clean_top_bar_edge.is_bottom() {
                window_rect.top + bar_local.top.round() as i32 - 4
            } else {
                window_rect.top + bar_local.bottom.round() as i32 + 4
            },
        };
        Some(TopBarContextMenuRequest {
            point,
            open_start_menu: hit_item == Some(CleanTopBarItem::StartLogo),
        })
    }


    /// Finalizes a brightness/volume drag and returns the host-side effects.
    /// Returns None when the pointer release was not ending a slider drag.
    pub(super) fn finish_popover_slider_drag(
        &mut self,
        lx: f32,
    ) -> Option<TopBarPointerReleaseResult> {
        if self.popover.take_brightness_drag() {
            let track = self.popover.layout.bright_track_r;
            let width = (track.right - track.left).max(8.0);
            let pct = (((lx - track.left) / width).clamp(0.0, 1.0) * 100.0).round() as u8;
            self.tray_bright_pct = pct;
            return Some(TopBarPointerReleaseResult {
                action: MacDockAction::TraySetBrightness(pct),
                mark_all_dirty: false,
            });
        }
        if self.popover.take_volume_drag() {
            let track = self.popover.layout.vol_track_r;
            let width = (track.right - track.left).max(8.0);
            let pct = (((lx - track.left) / width).clamp(0.0, 1.0) * 100.0).round() as u8;
            self.tray_vol_pct = pct;
            if pct > 0 {
                self.tray_vol_muted = false;
            }
            return Some(TopBarPointerReleaseResult {
                action: MacDockAction::TraySetVolume(pct),
                mark_all_dirty: true,
            });
        }
        None
    }


    /// Decides whether the released item matches the item that received pointer-down.
    /// A missing pressed item is accepted for input paths that do not record WM_LBUTTONDOWN.
    pub(super) fn accepts_click_release(
        clicked: Option<CleanTopBarItem>,
        pressed: Option<CleanTopBarItem>,
    ) -> bool {
        match clicked {
            Some(item) => pressed.map(|pressed_item| pressed_item == item).unwrap_or(true),
            None => false,
        }
    }

    /// Releases a top-bar pane pointer and snapshots the geometry needed by the host action adapter.
    pub(super) fn release_pane_pointer(
        &mut self,
        hwnd: HWND,
        lx: f32,
        ly: f32,
    ) -> Option<TopBarPaneReleaseContext> {
        let pane_index = self.pane_idx_for_hwnd(hwnd)?;
        let pane = &mut self.panes[pane_index];
        let (clicked, pressed) = pane.release_at(lx, ly);
        let slot_rect = clicked.and_then(|item| {
            pane.slots
                .iter()
                .find(|slot| slot.item == item)
                .map(|slot| slot.rect)
        });
        let click_accepted = Self::accepts_click_release(clicked, pressed);
        Some(TopBarPaneReleaseContext {
            pane_index,
            clicked,
            click_accepted,
            monitor_rect: pane.monitor_rect,
            window_rect: pane.win_rect,
            bar_local: pane.bar_local,
            slot_rect,
            dpi_u: pane.dpi_u,
        })
    }


    /// Applies Wi-Fi-related popover click transitions without doing host I/O,
    /// rendering, focus changes or dispatching operating-system actions.
    pub(super) fn apply_wifi_popover_hit(
        &mut self,
        hit: &TopBarPopoverHit,
    ) -> Option<TopBarPopoverClickResult> {
        let mut result = TopBarPopoverClickResult {
            action: MacDockAction::None,
            render_popover: false,
            mark_all_dirty: false,
            focus_popover: false,
        };
        match hit {
            TopBarPopoverHit::ToggleWifi => {
                self.tray_wifi_on = !self.tray_wifi_on;
                if !self.tray_wifi_on {
                    self.popover.wifi_pass_ssid = None;
                    self.popover.wifi_pass_buf.clear();
                }
                result.action = MacDockAction::TrayToggleWifi;
                result.render_popover = true;
                result.mark_all_dirty = true;
            }
            TopBarPopoverHit::WifiRefresh => {
                self.tray_wifi_status_msg.clear();
                result.action = MacDockAction::TrayRefreshWifi;
                result.render_popover = true;
            }
            TopBarPopoverHit::WifiRowAction(vis_idx) => {
                let idx = self.popover.cc_scroll + *vis_idx;
                let Some(net) = self.tray_wifi_networks.get(idx).cloned() else {
                    return Some(result);
                };
                if net.connected {
                    if let Some(network) = self.tray_wifi_networks.get_mut(idx) {
                        network.connected = false;
                    }
                    self.tray_wifi_name = "Disconnected".to_string();
                    result.action = MacDockAction::TrayDisconnectWifi;
                    result.render_popover = true;
                    result.mark_all_dirty = true;
                } else if net.has_profile || !net.secured {
                    self.popover.wifi_pass_ssid = None;
                    self.popover.wifi_pass_buf.clear();
                    self.tray_wifi_status_msg = format!("Connecting to {}…", net.ssid);
                    result.action = MacDockAction::TrayConnectWifi {
                        ssid: net.ssid,
                        profile_name: net.profile_name,
                        password: None,
                        auth_kind: net.auth_kind,
                    };
                    result.render_popover = true;
                } else {
                    self.popover.wifi_pass_ssid = Some(net.ssid);
                    self.popover.wifi_pass_auth = net.auth_kind;
                    self.popover.wifi_pass_buf.clear();
                    self.popover.wifi_pass_reveal = false;
                    self.tray_wifi_status_msg.clear();
                    result.render_popover = true;
                    result.focus_popover = true;
                }
            }
            TopBarPopoverHit::WifiPassReveal => {
                self.popover.wifi_pass_reveal = !self.popover.wifi_pass_reveal;
                result.render_popover = true;
            }
            TopBarPopoverHit::WifiPassCancel => {
                self.popover.wifi_pass_ssid = None;
                self.popover.wifi_pass_buf.clear();
                self.popover.wifi_pass_reveal = false;
                result.render_popover = true;
            }
            TopBarPopoverHit::WifiPassConnect => {
                let (action, render) = self.submit_wifi_password_connect();
                result.action = action;
                result.render_popover = render;
            }
            _ => return None,
        }
        Some(result)
    }


    /// Applies Bluetooth-related Control Center click transitions without host I/O.
    pub(super) fn apply_bluetooth_popover_hit(
        &mut self,
        hit: &TopBarPopoverHit,
    ) -> Option<TopBarPopoverClickResult> {
        let mut result = TopBarPopoverClickResult {
            action: MacDockAction::None,
            render_popover: false,
            mark_all_dirty: false,
            focus_popover: false,
        };
        match hit {
            TopBarPopoverHit::ToggleBluetooth => {
                self.tray_bt_on = !self.tray_bt_on;
                self.tray_bt_sub = if self.tray_bt_on {
                    "On".to_string()
                } else {
                    "Off".to_string()
                };
                result.action = MacDockAction::TrayToggleBt;
                result.render_popover = true;
            }
            TopBarPopoverHit::BtRefresh => {
                self.tray_bt_status_msg.clear();
                result.action = MacDockAction::TrayRefreshBt;
                result.render_popover = true;
            }
            TopBarPopoverHit::BtRowAction(vis_idx) => {
                let target = if self.popover.cc_page == ControlCenterPage::Cast {
                    self.tray_bt_devices
                        .iter()
                        .filter(|device| device.kind == BtDeviceKind::Audio)
                        .nth(*vis_idx)
                        .cloned()
                } else {
                    let idx = self.popover.cc_scroll + *vis_idx;
                    self.tray_bt_devices.get(idx).cloned()
                };
                let Some(device) = target else {
                    return Some(result);
                };
                let connect = !device.connected;
                if let Some(existing) = self
                    .tray_bt_devices
                    .iter_mut()
                    .find(|entry| entry.address == device.address && entry.name == device.name)
                {
                    existing.connected = connect;
                }
                self.tray_bt_status_msg = if connect {
                    format!("Connecting {}…", device.name)
                } else {
                    format!("Disconnecting {}…", device.name)
                };
                result.action = MacDockAction::TrayToggleBtDevice {
                    name: device.name,
                    address: device.address,
                    connect,
                };
                result.render_popover = true;
            }
            _ => return None,
        }
        Some(result)
    }


    /// Applies local quick-toggle state transitions and returns the native action to dispatch.
    pub(super) fn apply_quick_toggle_popover_hit(
        &mut self,
        hit: &TopBarPopoverHit,
    ) -> Option<TopBarPopoverClickResult> {
        let mut result = TopBarPopoverClickResult {
            action: MacDockAction::None,
            render_popover: true,
            mark_all_dirty: false,
            focus_popover: false,
        };
        match hit {
            TopBarPopoverHit::ToggleHotspot => {
                self.tray_hot_on = !self.tray_hot_on;
                result.action = MacDockAction::TrayToggleHotspot;
            }
            TopBarPopoverHit::ToggleNightLight => {
                self.tray_night_on = !self.tray_night_on;
                result.action = MacDockAction::TrayToggleNightLight;
            }
            TopBarPopoverHit::ToggleAirplane => {
                self.tray_air_on = !self.tray_air_on;
                result.action = MacDockAction::TrayToggleAirplane;
            }
            TopBarPopoverHit::ToggleEnergySaver => {
                self.tray_bat_saver = !self.tray_bat_saver;
                result.action = MacDockAction::TrayToggleEnergySaver;
                result.mark_all_dirty = true;
            }
            TopBarPopoverHit::ToggleNearby => {
                self.tray_near_on = !self.tray_near_on;
                result.action = MacDockAction::TrayToggleNearby;
            }
            TopBarPopoverHit::ToggleCaptions => {
                self.tray_cap_on = !self.tray_cap_on;
                result.action = MacDockAction::TrayToggleCaptions;
            }
            _ => return None,
        }
        Some(result)
    }


    /// Applies display projection and audio-output selection state for Control Center.
    pub(super) fn apply_display_audio_popover_hit(
        &mut self,
        hit: &TopBarPopoverHit,
    ) -> Option<TopBarPopoverClickResult> {
        let mut result = TopBarPopoverClickResult {
            action: MacDockAction::None,
            render_popover: false,
            mark_all_dirty: false,
            focus_popover: false,
        };
        match hit {
            TopBarPopoverHit::ProjectMode(mode) => {
                let topology = match *mode {
                    0 => ProjectTopology::PcOnly,
                    1 => ProjectTopology::Duplicate,
                    2 => ProjectTopology::Extend,
                    _ => ProjectTopology::SecondOnly,
                };
                self.tray_project_topology = topology;
                result.action = MacDockAction::TraySetProjectTopology(topology);
                result.render_popover = true;
            }
            TopBarPopoverHit::AudioOutputRow(visible_index) => {
                let index = self.popover.cc_scroll + *visible_index;
                let Some(device) = self.tray_audio_outputs.get(index).cloned() else {
                    return Some(result);
                };
                for output in &mut self.tray_audio_outputs {
                    output.is_default = output.id == device.id;
                }
                result.action = MacDockAction::TraySetAudioOutput(device.id);
                result.render_popover = true;
            }
            _ => return None,
        }
        Some(result)
    }


    /// Applies local audio, media and calendar interactions from the popover.
    pub(super) fn apply_audio_media_calendar_hit(
        &mut self,
        hit: &TopBarPopoverHit,
        lx: f32,
    ) -> Option<TopBarPopoverClickResult> {
        let mut result = TopBarPopoverClickResult {
            action: MacDockAction::None,
            render_popover: true,
            mark_all_dirty: false,
            focus_popover: false,
        };
        match hit {
            TopBarPopoverHit::BrightnessTrack => {
                let track = self.popover.layout.bright_track_r;
                let width = (track.right - track.left).max(8.0);
                let percent = (((lx - track.left) / width).clamp(0.0, 1.0) * 100.0).round() as u8;
                self.tray_bright_pct = percent;
                result.action = MacDockAction::TraySetBrightness(percent);
            }
            TopBarPopoverHit::ToggleMute => {
                self.tray_vol_muted = !self.tray_vol_muted;
                result.action = MacDockAction::TrayToggleMute;
                result.mark_all_dirty = true;
            }
            TopBarPopoverHit::VolumeTrack => {
                let track = self.popover.layout.vol_track_r;
                let width = (track.right - track.left).max(8.0);
                let percent = (((lx - track.left) / width).clamp(0.0, 1.0) * 100.0).round() as u8;
                self.tray_vol_pct = percent;
                if percent > 0 {
                    self.tray_vol_muted = false;
                }
                result.action = MacDockAction::TraySetVolume(percent);
                result.mark_all_dirty = true;
            }
            TopBarPopoverHit::VolumePreset(percent) => {
                self.tray_vol_pct = *percent;
                self.tray_vol_muted = *percent == 0;
                result.action = if *percent == 0 {
                    MacDockAction::TrayToggleMute
                } else {
                    MacDockAction::TraySetVolume(*percent)
                };
                result.mark_all_dirty = true;
            }
            TopBarPopoverHit::MediaPlayPause => {
                self.media_playing = !self.media_playing;
                result.action = MacDockAction::MediaPlayPause;
            }
            TopBarPopoverHit::CalPrevMonth => {
                self.popover.cal_month_offset =
                    (self.popover.cal_month_offset - 1).clamp(-120, 120);
            }
            TopBarPopoverHit::CalNextMonth => {
                self.popover.cal_month_offset =
                    (self.popover.cal_month_offset + 1).clamp(-120, 120);
            }
            TopBarPopoverHit::CalToday => {
                self.popover.cal_month_offset = 0;
            }
            _ => return None,
        }
        Some(result)
    }


    /// Resets local Control Center navigation/input state before the host resizes and repaints it.
    pub(super) fn prepare_control_center_page(&mut self, page: ControlCenterPage) {
        self.popover.kind = TopBarPopoverKind::ControlCenter;
        self.popover.cc_page = page;
        self.popover.cc_scroll = 0;
        self.popover.wifi_pass_ssid = None;
        self.popover.wifi_pass_buf.clear();
        self.popover.wifi_pass_reveal = false;
        self.popover.hovered = None;
        self.popover.opened_at = Instant::now();
    }

    /// Computes and applies the state/geometry transition into a Control Center subpage.
    /// The host owns redraw, SetWindowPos and backdrop positioning.
    pub(super) fn prepare_control_center_promotion(
        &mut self,
        page: ControlCenterPage,
        cfg: &AppConfig,
    ) -> TopBarPopoverResize {
        let dpi_u = self.popover.dpi_u.clamp(1.0, 2.5);
        let qs_vis = QuickSettingsVis::from_cfg(cfg);
        let (width_dip, height_dip, _) =
            top_bar_popover_dims_cfg(TopBarPopoverKind::ControlCenter, page, qs_vis);
        let width = (width_dip * dpi_u).round() as i32;
        let height = (height_dip * dpi_u).round() as i32;
        let old_rect = self.popover.win_rect;
        let needs_resize = self.popover.kind != TopBarPopoverKind::ControlCenter
            || old_rect.right - old_rect.left != width
            || old_rect.bottom - old_rect.top != height;
        if needs_resize {
            let monitor = self.popover.mon_rect;
            let old_center_x = (old_rect.left + old_rect.right) / 2;
            let min_left = monitor.left + 4;
            let max_left = (monitor.right - width - 4).max(min_left);
            let left = (old_center_x - width / 2).clamp(min_left, max_left);
            // Keep the old bottom edge when the popover is in the lower half;
            // otherwise keep its top edge anchored.
            let near_bottom =
                (old_rect.bottom - monitor.top) > ((monitor.bottom - monitor.top) / 2);
            let min_top = monitor.top + 4;
            let max_top = (monitor.bottom - height - 4).max(min_top);
            let top = if near_bottom {
                (old_rect.bottom - height).clamp(min_top, max_top)
            } else {
                old_rect.top.clamp(min_top, max_top)
            };
            self.popover.win_rect = RECT {
                left,
                top,
                right: left + width,
                bottom: top + height,
            };
        }
        self.prepare_control_center_page(page);
        TopBarPopoverResize {
            window_rect: self.popover.win_rect,
            needs_resize,
        }
    }


    /// Maps navigation hits to their Control Center page and existing host action.
    /// The host still performs the monitor-aware resize, redraw and window presentation.
    pub(super) fn control_center_navigation_for_hit(
        &self,
        hit: &TopBarPopoverHit,
    ) -> Option<TopBarPopoverNavigation> {
        let (page, action) = match hit {
            TopBarPopoverHit::SubPageBack => {
                (ControlCenterPage::Main, MacDockAction::None)
            }
            TopBarPopoverHit::WifiRow => {
                (ControlCenterPage::Wifi, MacDockAction::TrayRefreshWifi)
            }
            TopBarPopoverHit::BluetoothRow => {
                (ControlCenterPage::Bluetooth, MacDockAction::TrayRefreshBt)
            }
            TopBarPopoverHit::OpenCast => {
                (ControlCenterPage::Cast, MacDockAction::TrayRefreshBt)
            }
            TopBarPopoverHit::OpenProject => {
                (ControlCenterPage::Project, MacDockAction::TrayOpenProject)
            }
            TopBarPopoverHit::OpenAudioPage => {
                (ControlCenterPage::Audio, MacDockAction::None)
            }
            _ => return None,
        };
        Some(TopBarPopoverNavigation { page, action })
    }


    /// Identifies popover commands that must be completed by the Win32 host.
    /// This keeps hit-to-command policy with TopBarState without moving shell I/O into it.
    pub(super) fn host_command_for_hit(
        &self,
        hit: &TopBarPopoverHit,
    ) -> Option<TopBarPopoverHostCommand> {
        match hit {
            TopBarPopoverHit::OpenBtSettings => {
                Some(TopBarPopoverHostCommand::OpenBluetoothSettings)
            }
            TopBarPopoverHit::CastScanSystem => {
                Some(TopBarPopoverHostCommand::ScanCastSystem)
            }
            TopBarPopoverHit::OpenDisplaySettings => {
                Some(TopBarPopoverHostCommand::OpenDisplaySettings)
            }
            TopBarPopoverHit::BatteryRow => {
                Some(TopBarPopoverHostCommand::OpenPowerSettings)
            }
            TopBarPopoverHit::OpenWindowsSettings => {
                Some(TopBarPopoverHostCommand::OpenWindowsSettings)
            }
            TopBarPopoverHit::OpenSoundSettings => {
                Some(TopBarPopoverHostCommand::OpenSoundSettings)
            }
            TopBarPopoverHit::OpenWifiSettings => {
                Some(TopBarPopoverHostCommand::OpenWifiSettings)
            }
            TopBarPopoverHit::OpenNotifications => {
                Some(TopBarPopoverHostCommand::OpenNotifications)
            }
            _ => None,
        }
    }


    /// Resolves each popover hit through one ordered state-owned routing path.
    /// The returned route separates local mutation from host rendering and Win32 execution.
    pub(super) fn route_popover_click(
        &mut self,
        hit: &TopBarPopoverHit,
        lx: f32,
    ) -> TopBarPopoverClickRoute {
        if let Some(result) = self.apply_wifi_popover_hit(hit) {
            return TopBarPopoverClickRoute::State(result);
        }
        if let Some(result) = self.apply_bluetooth_popover_hit(hit) {
            return TopBarPopoverClickRoute::State(result);
        }
        if let Some(result) = self.apply_quick_toggle_popover_hit(hit) {
            return TopBarPopoverClickRoute::State(result);
        }
        if let Some(result) = self.apply_display_audio_popover_hit(hit) {
            return TopBarPopoverClickRoute::State(result);
        }
        if let Some(result) = self.apply_audio_media_calendar_hit(hit, lx) {
            return TopBarPopoverClickRoute::State(result);
        }
        if let Some(navigation) = self.control_center_navigation_for_hit(hit) {
            return TopBarPopoverClickRoute::Navigation(navigation);
        }
        if let Some(command) = self.host_command_for_hit(hit) {
            return TopBarPopoverClickRoute::HostCommand(command);
        }
        match hit {
            TopBarPopoverHit::MediaPrev => {
                TopBarPopoverClickRoute::Action(MacDockAction::MediaPrev)
            }
            TopBarPopoverHit::MediaNext => {
                TopBarPopoverClickRoute::Action(MacDockAction::MediaNext)
            }
            _ => TopBarPopoverClickRoute::Unhandled,
        }
    }


    /// Maps simple top-bar item hits to host commands without performing Win32 or shell I/O.
    pub(super) fn host_command_for_item(
        &self,
        item: &CleanTopBarItem,
    ) -> Option<TopBarPaneHostCommand> {
        match item {
            CleanTopBarItem::StartLogo => Some(TopBarPaneHostCommand::ShowStartMenu),
            CleanTopBarItem::ActiveApp | CleanTopBarItem::MenuWindows => {
                Some(TopBarPaneHostCommand::SwitchTaskView)
            }
            CleanTopBarItem::MenuFiles => Some(TopBarPaneHostCommand::OpenExplorer),
            CleanTopBarItem::MenuStudio => Some(TopBarPaneHostCommand::OpenSettingsDock),
            CleanTopBarItem::Search => Some(TopBarPaneHostCommand::Search),
            _ => None,
        }
    }

    /// Resolves the MenuDock click anchor and stores the active monitor target.
    /// The host remains responsible for opening the existing native context menu.
    pub(super) fn menu_dock_context_request(
        &mut self,
        hwnd: HWND,
        release: &TopBarPaneReleaseContext,
        lx: f32,
        at_bottom: bool,
    ) -> POINT {
        self.active_menu_target = (hwnd, release.monitor_rect);
        let anchor_x = release
            .slot_rect
            .map(|rect| {
                release.window_rect.left + ((rect.left + rect.right) * 0.5).round() as i32
            })
            .unwrap_or(release.window_rect.left + lx.round() as i32);
        let anchor_y = if at_bottom {
            release.window_rect.top + release.bar_local.top.round() as i32 - 4
        } else {
            release.window_rect.top + release.bar_local.bottom.round() as i32 + 4
        };
        POINT {
            x: anchor_x,
            y: anchor_y,
        }
    }


    /// Builds the screen-space anchor/shelf metrics for the native hidden-tray overflow host.
    /// The actual Explorer tray-overflow window remains owned by the Win32 engine.
    pub(super) fn hidden_tray_bar_spec(
        &self,
        release: &TopBarPaneReleaseContext,
        lx: f32,
        at_bottom: bool,
        top_bar_height_px: u8,
        corner_radius: i32,
    ) -> TrayBarSpec {
        let anchor_rect = release
            .slot_rect
            .map(|rect| RECT {
                left: release.window_rect.left + rect.left.round() as i32,
                top: release.window_rect.top + rect.top.round() as i32,
                right: release.window_rect.left + rect.right.round() as i32,
                bottom: release.window_rect.top + rect.bottom.round() as i32,
            })
            .unwrap_or(RECT {
                left: release.window_rect.left + lx.round() as i32 - 12,
                top: release.window_rect.top + release.bar_local.top.round() as i32,
                right: release.window_rect.left + lx.round() as i32 + 12,
                bottom: release.window_rect.top + release.bar_local.bottom.round() as i32,
            });
        let top_shelf_rect = RECT {
            left: release.window_rect.left + release.bar_local.left.round() as i32,
            top: release.window_rect.top + release.bar_local.top.round() as i32,
            right: release.window_rect.left + release.bar_local.right.round() as i32,
            bottom: release.window_rect.top + release.bar_local.bottom.round() as i32,
        };
        let u = release.dpi_u;
        TrayBarSpec {
            anchor_rect,
            shelf_rect: if top_shelf_rect.right > top_shelf_rect.left {
                top_shelf_rect
            } else {
                anchor_rect
            },
            edge: if at_bottom {
                MacDockEdge::Bottom
            } else {
                MacDockEdge::Top
            },
            base_icon_px: (top_bar_height_px.clamp(32, 48) as f32) * u,
            corner_radius_px: (corner_radius.clamp(10, 18) as f32) * u,
            dpi_u: u,
        }
    }


    /// Builds the shared screen-space anchor passed to the native popover host.
    /// Slot-centred positioning and the pointer fallback are common to Quick Settings and Clock.
    pub(super) fn popover_anchor_for_release(
        &self,
        release: &TopBarPaneReleaseContext,
        lx: f32,
    ) -> TopBarPopoverAnchor {
        let anchor_x = release
            .slot_rect
            .map(|rect| {
                release.window_rect.left + ((rect.left + rect.right) * 0.5).round() as i32
            })
            .unwrap_or(release.window_rect.left + lx.round() as i32);
        let bar_screen = RECT {
            left: release.window_rect.left + release.bar_local.left.round() as i32,
            top: release.window_rect.top + release.bar_local.top.round() as i32,
            right: release.window_rect.left + release.bar_local.right.round() as i32,
            bottom: release.window_rect.top + release.bar_local.bottom.round() as i32,
        };
        TopBarPopoverAnchor {
            anchor_x,
            bar_screen,
            monitor_rect: release.monitor_rect,
            dpi_u: release.dpi_u,
        }
    }



    pub(super) fn render_popover_surface(
        &mut self,
        hinst: HINSTANCE,
        graphics: &mut SharedGraphicsContext,
        monitor_backdrops: &[super::MonitorBackdropPane],
        cfg: &AppConfig,
    ) {
        if !self.popover.visible || self.popover.hwnd.0.is_null() || !graphics.ensure_graphics() {
            return;
        }
        graphics.ensure_label_text_format(cfg, self.popover.dpi_u);
        let cw = (self.popover.win_rect.right - self.popover.win_rect.left).max(16);
        let ch = (self.popover.win_rect.bottom - self.popover.win_rect.top).max(16);
        if !self.popover.surface.ensure_size(cw, ch) {
            return;
        }
        let u = self.popover.dpi_u;
        let (vis_items, radio_on) = match (self.popover.kind, self.popover.cc_page) {
            (TopBarPopoverKind::ControlCenter, ControlCenterPage::Wifi) => {
                let start = self.popover.cc_scroll.min(self.tray_wifi_networks.len());
                (self.tray_wifi_networks.len().saturating_sub(start), self.tray_wifi_on)
            }
            (TopBarPopoverKind::ControlCenter, ControlCenterPage::Bluetooth) => {
                let start = self.popover.cc_scroll.min(self.tray_bt_devices.len());
                (self.tray_bt_devices.len().saturating_sub(start), self.tray_bt_on)
            }
            (TopBarPopoverKind::ControlCenter, ControlCenterPage::Audio) => {
                let start = self.popover.cc_scroll.min(self.tray_audio_outputs.len());
                (self.tray_audio_outputs.len().saturating_sub(start), true)
            }
            (TopBarPopoverKind::ControlCenter, ControlCenterPage::Cast) => {
                let cnt = self
                    .tray_bt_devices
                    .iter()
                    .filter(|d| d.kind == BtDeviceKind::Audio)
                    .count();
                (cnt, true)
            }
            _ => (0, true),
        };
        let qs_vis = QuickSettingsVis::from_cfg(cfg);
        self.popover.layout = layout_top_bar_popover_page_cfg(
            self.popover.kind,
            self.popover.cc_page,
            qs_vis,
            self.popover.wifi_pass_ssid.is_some(),
            radio_on,
            vis_items,
            u,
        );
        let pr = self.popover.layout.panel_r;
        let screen_panel = RECT {
            left: self.popover.win_rect.left + pr.left.round() as i32 + 2,
            top: self.popover.win_rect.top + pr.top.round() as i32 + 2,
            right: (self.popover.win_rect.left + pr.right.round() as i32 - 2).max(self.popover.win_rect.left + 8),
            bottom: (self.popover.win_rect.top + pr.bottom.round() as i32 - 2).max(self.popover.win_rect.top + 8),
        };
        let abgr = clean_acrylic_tint_abgr_for_cfg(cfg, true, cfg.tint_alpha, 100);
        let live_hw = self.popover.backdrop.sync_pills(
            hinst,
            &mut graphics.liquid_ctx,
            self.popover.hwnd,
            &[AcrylicPillRect {
                screen_rect: screen_panel,
                rounded: true,
            }],
            abgr,
            true,
        );

        let st: SYSTEMTIME = unsafe { GetLocalTime() };
        let days = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
        let months = [
            "January", "February", "March", "April", "May", "June",
            "July", "August", "September", "October", "November", "December",
        ];
        let time_big = if cfg.widgets_24h {
            format!("{:02}:{:02}", st.wHour, st.wMinute)
        } else {
            let pm = st.wHour >= 12;
            let h12 = match st.wHour % 12 { 0 => 12, h => h };
            format!("{}:{:02} {}", h12, st.wMinute, if pm { "PM" } else { "AM" })
        };
        let date_full = format!(
            "{}, {} {}, {}",
            days[(st.wDayOfWeek as usize).min(6)],
            months[st.wMonth.saturating_sub(1).min(11) as usize],
            st.wDay,
            st.wYear
        );
        let cur_abs_m = (st.wYear as i32) * 12 + (st.wMonth.saturating_sub(1) as i32);
        let view_abs_m = (cur_abs_m + self.popover.cal_month_offset).max(12);
        let view_year = view_abs_m / 12;
        let view_month = ((view_abs_m % 12) + 1) as u32;
        let is_current_month = self.popover.cal_month_offset == 0;
        let view_month_title = format!(
            "{} {}",
            months[view_month.saturating_sub(1).min(11) as usize],
            view_year
        );
        let info = TopBarPopoverInfo {
            kind: self.popover.kind,
            cc_page: self.popover.cc_page,
            qs_vis,
            cc_scroll: self.popover.cc_scroll,
            wifi_on: self.tray_wifi_on,
            wifi_name: &self.tray_wifi_name,
            wifi_signal: self.tray_wifi_signal,
            wifi_networks: &self.tray_wifi_networks,
            wifi_status_msg: &self.tray_wifi_status_msg,
            wifi_pass_ssid: self.popover.wifi_pass_ssid.as_deref(),
            wifi_pass_buf: &self.popover.wifi_pass_buf,
            wifi_pass_reveal: self.popover.wifi_pass_reveal,
            bt_on: self.tray_bt_on,
            bt_sub: &self.tray_bt_sub,
            bt_devices: &self.tray_bt_devices,
            bt_status_msg: &self.tray_bt_status_msg,
            project_topology: self.tray_project_topology,
            audio_outputs: &self.tray_audio_outputs,
            hot_on: self.tray_hot_on,
            air_on: self.tray_air_on,
            night_on: self.tray_night_on,
            near_on: self.tray_near_on,
            cap_on: self.tray_cap_on,
            bright_pct: self.tray_bright_pct,
            vol_pct: self.tray_vol_pct,
            vol_muted: self.tray_vol_muted,
            bat_pct: self.tray_bat_pct,
            bat_charging: self.tray_bat_charging,
            bat_saver: self.tray_bat_saver,
            media_title: &self.media_title,
            media_artist: &self.media_artist,
            media_playing: self.media_playing,
            time_big: &time_big,
            date_full: &date_full,
            view_month_title: &view_month_title,
            year: view_year,
            month: view_month,
            today: st.wDay as u32,
            is_current_month,
            hovered: self.popover.hovered,
        };

        if graphics.solid_brush.is_none() {
            if let Some(ref rt) = graphics.dc_rt {
                graphics.solid_brush =
                    unsafe { rt.CreateSolidColorBrush(&rgba(255, 255, 255, 1.0), None).ok() };
            }
        }
        let Some(ref rt) = graphics.dc_rt else {
            return;
        };
        let rc = RECT { left: 0, top: 0, right: cw, bottom: ch };
        unsafe {
            if rt.BindDC(self.popover.surface.mem_dc, &rc).is_err() {
                return;
            }
            rt.BeginDraw();
            rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            rt.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }));
            let allow_sw_popover_backdrop = !live_hw
                && matches!(
                    cfg.surface_mode,
                    crate::config::SurfaceMode::Blur | crate::config::SurfaceMode::Acrylic
                );
            let fallback_ctx = if allow_sw_popover_backdrop {
                monitor_backdrops.iter().find(|p| p.monitor_rect == self.popover.mon_rect).and_then(|p| {
                    p.backdrop.bitmap.as_ref().map(|bmp| DockBackdropCtx {
                        bmp: bmp.clone(),
                        bmp_w: p.backdrop.size.0.max(1) as f32,
                        bmp_h: p.backdrop.size.1.max(1) as f32,
                        mon_left: p.monitor_rect.left as f32,
                        mon_top: p.monitor_rect.top as f32,
                        mon_w: (p.monitor_rect.right - p.monitor_rect.left).max(1) as f32,
                        mon_h: (p.monitor_rect.bottom - p.monitor_rect.top).max(1) as f32,
                        canvas_left: self.popover.win_rect.left as f32,
                        canvas_top: self.popover.win_rect.top as f32,
                    })
                })
            } else {
                None
            };
            let _guard = bind_active_dock_backdrop_full(fallback_ctx, live_hw, cfg.tint_alpha, 100);
            if let (Some(br), Some(tf_b), Some(tf_r), Some(tf_l)) = (
                graphics.solid_brush.clone(),
                graphics.tf_top_bold.as_ref().or(graphics.tf_tip.as_ref()),
                graphics.tf_top_reg.as_ref().or(graphics.tf_tip.as_ref()),
                graphics.tf_pop_left
                    .as_ref()
                    .or(graphics.tf_left.as_ref())
                    .or(graphics.tf_tip.as_ref()),
            ) {
                draw_top_bar_popover(
                    rt,
                    graphics.d2d.as_ref(),
                    &br,
                    tf_b,
                    tf_r,
                    tf_l,
                    &self.popover.layout,
                    &info,
                    cfg,
                    u,
                );
            }
            if rt.EndDraw(None, None).is_err() {
                return;
            }
            let dst_pt = POINT { x: self.popover.win_rect.left, y: self.popover.win_rect.top };
            let size = SIZE { cx: cw, cy: ch };
            let src_pt = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let _ = UpdateLayeredWindow(
                self.popover.hwnd,
                None,
                Some(&dst_pt),
                Some(&size),
                Some(self.popover.surface.mem_dc),
                Some(&src_pt),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
        }
    }
}

/// Host-visible outcome from a menu-bar input event.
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
        bar_spec: super::TrayBarSpec,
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
    pub(super) monitor_backdrops: Vec<super::MonitorBackdropPane>,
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
        if let Some(ref target) = self.graphics.dc_rt {
            crate::dock_themes::evict_luxury_hud_rt(target);
        }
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
        self.graphics.tf_tray = None;
        self.graphics.tf_tray_key = (0, 0);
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
        const HSHELL_WINDOWACTIVATED: u32 = 4;
        const HSHELL_RUDEAPPACTIVATED: u32 = 0x8004;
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

    /// Resolves right-click hit testing, active monitor target and native menu anchor.
    /// MenuBarEngine owns the request; the legacy parent still executes the existing menu host.
    pub(super) fn context_menu_request(
        &mut self,
        hwnd: HWND,
        lx: f32,
        ly: f32,
        cfg: &AppConfig,
    ) -> Option<TopBarContextMenuRequest> {
        self.top_bar.context_menu_request(hwnd, lx, ly, cfg)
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
        backdrop: &mut super::MonitorBackdropCache,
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
                let mut fallback_backdrop = super::MonitorBackdropCache::new();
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
        let foreground = super::collect_foreground_window(
            foreground_hwnd,
            &mut self.proc_cache,
            &mut self.hwnd_aumid_cache,
        );
        let full_title = super::foreground_app_full_title(foreground.as_ref());
        let app_title = super::truncate_title(&full_title, 22);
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
                super::MonitorBackdropPane::new(monitor.rcMonitor)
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
            let previous_foreground = super::force_foreground_for_menu(menu_hwnd);
            if let Ok(menu) = CreatePopupMenu() {
                super::add_menu_item(menu, super::IDM_DOCK_TASKMGR, "Task Manager");
                super::add_menu_item(menu, super::IDM_DOCK_SHOW_DESKTOP, "Show Desktop");
                super::add_menu_item(menu, super::IDM_DOCK_EXPLORER, "File Explorer");
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

                if cfg.is_dock_bar_on() {
                    super::add_checked_item(
                        menu,
                        super::IDM_CLEAN_TOPBAR_DESK_ONLY,
                        "Top Bar: Desktop Only (Hide in Apps)",
                        cfg.clean_top_bar_desktop_only,
                    );
                    if let Ok(submenu) = CreatePopupMenu() {
                        super::add_checked_item(
                            submenu,
                            super::IDM_CLEAN_TOPBAR_TOP,
                            "Position: Top of Screen (Up)",
                            cfg.clean_top_bar_edge == CleanTopBarEdge::Top,
                        );
                        super::add_checked_item(
                            submenu,
                            super::IDM_CLEAN_TOPBAR_BOT,
                            "Position: Bottom of Screen",
                            cfg.clean_top_bar_edge == CleanTopBarEdge::Bottom,
                        );
                        super::add_checked_item(
                            submenu,
                            super::IDM_CLEAN_TOPBAR_STACKED,
                            "Position: Locked Below Bottom Dock",
                            cfg.clean_top_bar_edge == CleanTopBarEdge::BottomStacked,
                        );
                        let _ = AppendMenuW(submenu, MF_SEPARATOR, 0, PCWSTR::null());
                        super::add_checked_item(
                            submenu,
                            super::IDM_CLEAN_TOPBAR_AUTO,
                            "Style: Auto (Match Theme)",
                            cfg.clean_top_bar_style == CleanTopBarStyle::Auto,
                        );
                        super::add_checked_item(
                            submenu,
                            super::IDM_CLEAN_TOPBAR_FULL,
                            "Style: Full-Width macOS Bar",
                            cfg.clean_top_bar_style == CleanTopBarStyle::FullWidth,
                        );
                        super::add_checked_item(
                            submenu,
                            super::IDM_CLEAN_TOPBAR_FLOAT,
                            "Style: Floating Glass Pill",
                            cfg.clean_top_bar_style == CleanTopBarStyle::Floating,
                        );
                        let label = to_wide("Menu Bar Position & Style");
                        let _ = AppendMenuW(menu, MF_POPUP, submenu.0 as usize, PCWSTR(label.as_ptr()));
                    }
                    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                }
                super::add_menu_item(menu, super::IDM_DOCK_SETTINGS, "Menu Bar Settings...");
                let command = self.track_menu(menu_hwnd, menu, point, monitor, cfg);
                let _ = DestroyMenu(menu);
                match command {
                    super::IDM_DOCK_TASKMGR => {
                        keep_focus = true;
                        launch_app_path("taskmgr.exe");
                    }
                    super::IDM_DOCK_SHOW_DESKTOP => {
                        keep_focus = true;
                        send_win_chord(0x44);
                    }
                    super::IDM_DOCK_EXPLORER => {
                        keep_focus = true;
                        launch_app_path("explorer.exe");
                    }
                    super::IDM_CLEAN_TOPBAR_TOGGLE => {
                        if cfg.is_dock_bar_on() {
                            cfg.clean_top_bar_enabled = !cfg.clean_top_bar_enabled;
                            save_config(cfg);
                            action = MacDockAction::ConfigUpdated;
                        }
                    }
                    super::IDM_CLEAN_TOPBAR_TOP => {
                        cfg.clean_top_bar_enabled = true;
                        cfg.set_clean_top_bar_edge(CleanTopBarEdge::Top);
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::IDM_CLEAN_TOPBAR_BOT => {
                        cfg.clean_top_bar_enabled = true;
                        cfg.set_clean_top_bar_edge(CleanTopBarEdge::Bottom);
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::IDM_CLEAN_TOPBAR_STACKED => {
                        cfg.clean_top_bar_enabled = true;
                        cfg.set_clean_top_bar_edge(CleanTopBarEdge::BottomStacked);
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::IDM_CLEAN_TOPBAR_AUTO => {
                        cfg.clean_top_bar_style = CleanTopBarStyle::Auto;
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::IDM_CLEAN_TOPBAR_FULL => {
                        cfg.clean_top_bar_style = CleanTopBarStyle::FullWidth;
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::IDM_CLEAN_TOPBAR_FLOAT => {
                        cfg.clean_top_bar_style = CleanTopBarStyle::Floating;
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::IDM_CLEAN_TOPBAR_DESK_ONLY => {
                        cfg.clean_top_bar_desktop_only = !cfg.clean_top_bar_desktop_only;
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::IDM_DOCK_SETTINGS => {
                        keep_focus = true;
                        action = MacDockAction::OpenSettingsDock;
                    }
                    _ => {}
                }
            }
            if !keep_focus {
                super::restore_prev_fg(menu_hwnd, previous_foreground);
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
            let previous_foreground = super::force_foreground_for_menu(menu_hwnd);
            if let Ok(menu) = CreatePopupMenu() {
                let items = [
                    (super::IDM_WINX_APPS, "Installed Apps"),
                    (super::IDM_WINX_POWER, "Power Options"),
                    (super::IDM_WINX_EVENTVWR, "Event Viewer"),
                    (super::IDM_WINX_SYSTEM, "System"),
                    (super::IDM_WINX_DEVMGMT, "Device Manager"),
                    (super::IDM_WINX_NETWORK, "Network Connections"),
                    (super::IDM_WINX_DISKMGMT, "Disk Management"),
                    (super::IDM_WINX_COMPMGMT, "Computer Management"),
                ];
                for (id, label) in items {
                    super::add_menu_item(menu, id, label);
                }
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                super::add_menu_item(menu, super::IDM_WINX_TERMINAL, "Terminal");
                super::add_menu_item(menu, super::IDM_WINX_TERMINAL_ADMIN, "Terminal (Admin)");
                super::add_menu_item(menu, super::IDM_DOCK_TASKMGR, "Task Manager");
                super::add_menu_item(menu, super::IDM_WINX_SETTINGS, "Settings");
                super::add_menu_item(menu, super::IDM_DOCK_EXPLORER, "File Explorer");
                super::add_menu_item(menu, super::IDM_WINX_SEARCH, "Search");
                super::add_menu_item(menu, super::IDM_WINX_RUN, "Run...");
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                super::add_menu_item(menu, super::IDM_DOCK_SHOW_DESKTOP, "Desktop");
                super::add_menu_item(menu, super::IDM_WINX_LOCK, "Lock Screen");
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                super::append_clean_top_bar_quick_toggle(menu, cfg);
                super::add_menu_item(menu, super::IDM_DOCK_SETTINGS, "Menu Bar Settings...");

                let command = self.track_menu(menu_hwnd, menu, point, monitor, cfg);
                let _ = DestroyMenu(menu);
                match command {
                    super::IDM_WINX_APPS => { keep_focus = true; launch_app_path("ms-settings:appsfeatures"); }
                    super::IDM_WINX_POWER => { keep_focus = true; launch_app_path("ms-settings:powersleep"); }
                    super::IDM_WINX_EVENTVWR => { keep_focus = true; launch_app_path("eventvwr.msc"); }
                    super::IDM_WINX_SYSTEM => { keep_focus = true; launch_app_path("ms-settings:about"); }
                    super::IDM_WINX_DEVMGMT => { keep_focus = true; launch_app_path("devmgmt.msc"); }
                    super::IDM_WINX_NETWORK => { keep_focus = true; launch_app_path("ms-settings:network"); }
                    super::IDM_WINX_DISKMGMT => { keep_focus = true; launch_app_path("diskmgmt.msc"); }
                    super::IDM_WINX_COMPMGMT => { keep_focus = true; launch_app_path("compmgmt.msc"); }
                    super::IDM_WINX_TERMINAL => { keep_focus = true; launch_app_path("wt.exe"); }
                    super::IDM_WINX_TERMINAL_ADMIN => { keep_focus = true; super::run_as_admin("wt.exe"); }
                    super::IDM_DOCK_TASKMGR => { keep_focus = true; launch_app_path("taskmgr.exe"); }
                    super::IDM_WINX_SETTINGS => { keep_focus = true; launch_app_path("ms-settings:"); }
                    super::IDM_DOCK_EXPLORER => { keep_focus = true; launch_app_path("explorer.exe"); }
                    super::IDM_WINX_SEARCH => { keep_focus = true; send_win_chord(0x53); }
                    super::IDM_WINX_RUN => { keep_focus = true; send_win_chord(0x52); }
                    super::IDM_DOCK_SHOW_DESKTOP => { keep_focus = true; send_win_chord(0x44); }
                    super::IDM_WINX_LOCK => {
                        let verb = to_wide("open");
                        let file = to_wide("rundll32.exe");
                        let args = to_wide("user32.dll,LockWorkStation");
                        let _ = ShellExecuteW(None, PCWSTR(verb.as_ptr()), PCWSTR(file.as_ptr()),
                            PCWSTR(args.as_ptr()), PCWSTR::null(), SW_SHOWNORMAL);
                    }
                    super::IDM_CLEAN_TOPBAR_TOGGLE => {
                        cfg.clean_top_bar_enabled = !cfg.clean_top_bar_enabled;
                        save_config(cfg);
                        action = MacDockAction::ConfigUpdated;
                    }
                    super::IDM_DOCK_SETTINGS => {
                        keep_focus = true;
                        action = MacDockAction::OpenSettingsDock;
                    }
                    _ => {}
                }
            }
            if !keep_focus {
                super::restore_prev_fg(menu_hwnd, previous_foreground);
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

    pub(crate) fn handle_context_menu_release(
        &mut self,
        hwnd: HWND,
        lx: f32,
        ly: f32,
        cfg: &mut AppConfig,
    ) -> MacDockAction {
        self.handle_context_menu(hwnd, lx, ly, cfg)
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
            let previous_foreground = super::force_foreground_for_menu(menu_hwnd);
            let mut keep_focus = false;
            if let Ok(menu) = CreatePopupMenu() {
                let header = to_wide("Hidden Tray Icons (None Active)");
                let _ = AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, PCWSTR(header.as_ptr()));
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
                super::add_menu_item(menu, 1, "Retry Native Hidden Icons (Win + B)");
                super::add_menu_item(menu, 2, "Open Windows Taskbar Tray Settings...");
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
                super::restore_prev_fg(menu_hwnd, previous_foreground);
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

fn dpi_scale_from_dpi(dpi: u32) -> f32 {
    (dpi.max(96) as f32 / 96.0).clamp(1.0, 2.5)
}

#[cfg(test)]
mod dpi_tests {
    use super::{
        dpi_scale_from_dpi, ControlCenterPage, D2D_RECT_F, MacDockAction, MacDockEdge,
        MenuBarEngine, TopBarPane, TopBarPaneReleaseContext, TopBarState, TopBarPaneHostCommand,
        TopBarPopoverClickRoute, TopBarPopoverHostCommand, TopBarPopoverHit, TopBarPopoverKind,
        CleanTopBarItem,
    };
    use windows::Win32::Foundation::{HINSTANCE, HWND, RECT};

    #[test]
    fn menu_bar_engine_initializes_owned_top_bar_state() {
        let engine = MenuBarEngine::new(HINSTANCE::default());
        assert!(engine.top_bar.panes.is_empty());
        assert!(!engine.top_bar.popover.visible);
        assert!(engine.top_bar.popover.hwnd.0.is_null());
    }

    #[test]
    fn top_bar_dpi_scale_is_clamped_and_never_below_one() {
        assert_eq!(dpi_scale_from_dpi(0), 1.0);
        assert_eq!(dpi_scale_from_dpi(96), 1.0);
        assert_eq!(dpi_scale_from_dpi(120), 1.25);
        assert_eq!(dpi_scale_from_dpi(144), 1.5);
        assert_eq!(dpi_scale_from_dpi(192), 2.0);
        assert_eq!(dpi_scale_from_dpi(384), 2.5);
    }

    #[test]
    fn open_popover_layout_clamps_and_resets_owned_state() {
        let mut cfg = crate::config::AppConfig::default();
        let mut state = TopBarState::new();
        let monitor = RECT {
            left: 100,
            top: 40,
            right: 1420,
            bottom: 940,
        };
        let bar = RECT {
            left: 100,
            top: 40,
            right: 1420,
            bottom: 80,
        };

        state.popover.cc_page = ControlCenterPage::Wifi;
        state.popover.cc_scroll = 4;
        state.popover.wifi_pass_ssid = Some("test-network".to_string());
        state.popover.wifi_pass_buf = "secret".to_string();
        state.popover.wifi_pass_reveal = true;
        state.popover.hovered = Some(TopBarPopoverHit::ToggleWifi);
        state.popover.dragging_vol = true;
        state.popover.dragging_bright = true;
        state.popover.cal_month_offset = 9;

        let rect = state.prepare_open_popover(
            TopBarPopoverKind::ControlCenter,
            1400,
            bar,
            monitor,
            1.5,
            &cfg,
        );
        assert_eq!(state.popover.win_rect.left, rect.left);
        assert_eq!(state.popover.win_rect.top, rect.top);
        assert!(rect.left >= monitor.left + 4);
        assert!(rect.right <= monitor.right - 4);
        assert!(rect.top >= monitor.top + 4);
        assert!(rect.bottom <= monitor.bottom - 4);
        assert!(state.popover.visible);
        assert_eq!(state.popover.kind, TopBarPopoverKind::ControlCenter);
        assert_eq!(state.popover.cc_page, ControlCenterPage::Main);
        assert_eq!(state.popover.cc_scroll, 0);
        assert!(state.popover.wifi_pass_ssid.is_none());
        assert!(state.popover.wifi_pass_buf.is_empty());
        assert!(!state.popover.wifi_pass_reveal);
        assert!(state.popover.hovered.is_none());
        assert!(!state.popover.dragging_vol);
        assert!(!state.popover.dragging_bright);
        assert_eq!(state.popover.cal_month_offset, 9);
        assert_eq!(state.popover.mon_rect.left, monitor.left);
        assert_eq!(state.popover.dpi_u, 1.5);

        state.popover.cal_month_offset = 12;
        cfg.clean_top_bar_edge = crate::config::CleanTopBarEdge::Bottom;
        let bottom_bar = RECT {
            left: 100,
            top: 900,
            right: 1420,
            bottom: 940,
        };
        let bottom_rect = state.prepare_open_popover(
            TopBarPopoverKind::ClockCalendar,
            120,
            bottom_bar,
            monitor,
            1.5,
            &cfg,
        );
        assert!(bottom_rect.left >= monitor.left + 4);
        assert!(bottom_rect.right <= monitor.right - 4);
        assert!(bottom_rect.bottom < bottom_bar.bottom);
        assert_eq!(state.popover.cal_month_offset, 0);
        assert_eq!(state.popover.kind, TopBarPopoverKind::ClockCalendar);
    }

    #[test]
    fn control_center_promotion_preserves_vertical_anchor_and_avoids_repeat_resize() {
        let cfg = crate::config::AppConfig::default();
        let mut state = TopBarState::new();
        let monitor = RECT {
            left: 0,
            top: 0,
            right: 1600,
            bottom: 2400,
        };
        let old_rect = RECT {
            left: 700,
            top: 1600,
            right: 940,
            bottom: 1800,
        };
        state.popover.kind = TopBarPopoverKind::Wifi;
        state.popover.visible = true;
        state.popover.mon_rect = monitor;
        state.popover.win_rect = old_rect;
        state.popover.dpi_u = 1.25;
        state.popover.cc_scroll = 5;
        state.popover.wifi_pass_ssid = Some("network".to_string());
        state.popover.wifi_pass_buf = "password".to_string();

        let promoted = state.prepare_control_center_promotion(ControlCenterPage::Wifi, &cfg);
        assert!(promoted.needs_resize);
        assert_eq!(promoted.window_rect.bottom, old_rect.bottom);
        assert!(promoted.window_rect.left >= monitor.left + 4);
        assert!(promoted.window_rect.right <= monitor.right - 4);
        assert!(promoted.window_rect.top >= monitor.top + 4);
        assert!(promoted.window_rect.bottom <= monitor.bottom - 4);
        assert_eq!(
            (promoted.window_rect.left + promoted.window_rect.right) / 2,
            (old_rect.left + old_rect.right) / 2
        );
        assert_eq!(state.popover.kind, TopBarPopoverKind::ControlCenter);
        assert_eq!(state.popover.cc_page, ControlCenterPage::Wifi);
        assert_eq!(state.popover.cc_scroll, 0);
        assert!(state.popover.wifi_pass_ssid.is_none());
        assert!(state.popover.wifi_pass_buf.is_empty());

        let repeated = state.prepare_control_center_promotion(ControlCenterPage::Wifi, &cfg);
        assert!(!repeated.needs_resize);
        assert_eq!(repeated.window_rect.left, promoted.window_rect.left);
        assert_eq!(repeated.window_rect.top, promoted.window_rect.top);
        assert_eq!(repeated.window_rect.right, promoted.window_rect.right);
        assert_eq!(repeated.window_rect.bottom, promoted.window_rect.bottom);
    }

    #[test]
    fn control_center_promotion_preserves_top_anchor_for_upper_popovers() {
        let cfg = crate::config::AppConfig::default();
        let mut state = TopBarState::new();
        let monitor = RECT {
            left: 0,
            top: 0,
            right: 1600,
            bottom: 2400,
        };
        let old_rect = RECT {
            left: 400,
            top: 160,
            right: 640,
            bottom: 360,
        };
        state.popover.kind = TopBarPopoverKind::Wifi;
        state.popover.mon_rect = monitor;
        state.popover.win_rect = old_rect;
        state.popover.dpi_u = 1.25;

        let promoted = state.prepare_control_center_promotion(ControlCenterPage::Audio, &cfg);
        assert!(promoted.needs_resize);
        assert_eq!(promoted.window_rect.top, old_rect.top);
        assert!(promoted.window_rect.left >= monitor.left + 4);
        assert!(promoted.window_rect.right <= monitor.right - 4);
        assert!(promoted.window_rect.bottom <= monitor.bottom - 4);
    }

    #[test]
    fn wifi_compact_and_expanded_page_share_toggle_close_behavior() {
        let mut state = TopBarState::new();
        state.popover.visible = true;
        state.popover.kind = TopBarPopoverKind::ControlCenter;
        state.popover.cc_page = ControlCenterPage::Wifi;
        assert!(state.close_popover_if_same_kind(TopBarPopoverKind::Wifi));
        assert!(!state.popover.visible);

        state.popover.visible = true;
        state.popover.kind = TopBarPopoverKind::ControlCenter;
        state.popover.cc_page = ControlCenterPage::Bluetooth;
        assert!(!state.close_popover_if_same_kind(TopBarPopoverKind::Wifi));
        assert!(state.popover.visible);
    }

    #[test]
    fn popover_anchor_uses_slot_center_and_pointer_fallback() {
        let state = TopBarState::new();
        let release = TopBarPaneReleaseContext {
            pane_index: 0,
            clicked: Some(CleanTopBarItem::Clock),
            click_accepted: true,
            monitor_rect: RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            },
            window_rect: RECT {
                left: 100,
                top: 0,
                right: 2020,
                bottom: 60,
            },
            bar_local: D2D_RECT_F {
                left: 0.0,
                top: 10.0,
                right: 1920.0,
                bottom: 50.0,
            },
            slot_rect: Some(D2D_RECT_F {
                left: 500.0,
                top: 10.0,
                right: 600.0,
                bottom: 50.0,
            }),
            dpi_u: 1.5,
        };

        let anchor = state.popover_anchor_for_release(&release, 555.0);
        assert_eq!(anchor.anchor_x, 650);
        assert_eq!(anchor.bar_screen.left, 100);
        assert_eq!(anchor.bar_screen.top, 10);
        assert_eq!(anchor.bar_screen.right, 2020);
        assert_eq!(anchor.bar_screen.bottom, 50);
        assert_eq!(anchor.monitor_rect.right, 1920);
        assert_eq!(anchor.dpi_u, 1.5);

        let mut pointer_fallback = release;
        pointer_fallback.slot_rect = None;
        let fallback = state.popover_anchor_for_release(&pointer_fallback, 555.0);
        assert_eq!(fallback.anchor_x, 655);
    }

    #[test]
    fn hidden_tray_spec_preserves_slot_fallback_edge_and_dpi_metrics() {
        let state = TopBarState::new();
        let release = TopBarPaneReleaseContext {
            pane_index: 0,
            clicked: Some(CleanTopBarItem::HiddenTray),
            click_accepted: true,
            monitor_rect: RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            },
            window_rect: RECT {
                left: 100,
                top: 0,
                right: 2020,
                bottom: 60,
            },
            bar_local: D2D_RECT_F {
                left: 0.0,
                top: 10.0,
                right: 1920.0,
                bottom: 50.0,
            },
            slot_rect: Some(D2D_RECT_F {
                left: 500.0,
                top: 10.0,
                right: 540.0,
                bottom: 50.0,
            }),
            dpi_u: 1.5,
        };

        let top_spec = state.hidden_tray_bar_spec(&release, 555.0, false, 40, 14);
        assert_eq!(top_spec.anchor_rect.left, 600);
        assert_eq!(top_spec.anchor_rect.right, 640);
        assert_eq!(top_spec.anchor_rect.top, 10);
        assert_eq!(top_spec.shelf_rect.left, 100);
        assert_eq!(top_spec.shelf_rect.right, 2020);
        assert_eq!(top_spec.edge, MacDockEdge::Top);
        assert_eq!(top_spec.base_icon_px, 60.0);
        assert_eq!(top_spec.corner_radius_px, 21.0);
        assert_eq!(top_spec.dpi_u, 1.5);

        let bottom_spec = state.hidden_tray_bar_spec(&release, 555.0, true, 40, 14);
        assert_eq!(bottom_spec.edge, MacDockEdge::Bottom);

        let mut pointer_fallback = release;
        pointer_fallback.slot_rect = None;
        let fallback = state.hidden_tray_bar_spec(&pointer_fallback, 555.0, false, 40, 14);
        assert_eq!(fallback.anchor_rect.left, 643);
        assert_eq!(fallback.anchor_rect.right, 667);
        assert_eq!(fallback.anchor_rect.top, 10);
        assert_eq!(fallback.anchor_rect.bottom, 50);
    }

    #[test]
    fn menu_dock_context_anchor_uses_slot_center_and_bar_edge() {
        let mut state = TopBarState::new();
        let monitor_rect = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let release = TopBarPaneReleaseContext {
            pane_index: 0,
            clicked: Some(CleanTopBarItem::MenuDock),
            click_accepted: true,
            monitor_rect,
            window_rect: RECT {
                left: 100,
                top: 0,
                right: 2020,
                bottom: 60,
            },
            bar_local: D2D_RECT_F {
                left: 0.0,
                top: 10.0,
                right: 1920.0,
                bottom: 50.0,
            },
            slot_rect: Some(D2D_RECT_F {
                left: 500.0,
                top: 10.0,
                right: 600.0,
                bottom: 50.0,
            }),
            dpi_u: 1.0,
        };

        let top_anchor =
            state.menu_dock_context_request(HWND::default(), &release, 555.0, false);
        assert_eq!(top_anchor.x, 650);
        assert_eq!(top_anchor.y, 54);
        assert_eq!(state.active_menu_target.1.left, 0);
        assert_eq!(state.active_menu_target.1.right, 1920);

        let bottom_anchor =
            state.menu_dock_context_request(HWND::default(), &release, 555.0, true);
        assert_eq!(bottom_anchor.x, 650);
        assert_eq!(bottom_anchor.y, 6);
    }

    #[test]
    fn pane_click_release_requires_matching_press_or_no_recorded_press() {
        assert!(TopBarState::accepts_click_release(
            Some(CleanTopBarItem::StartLogo),
            None
        ));
        assert!(TopBarState::accepts_click_release(
            Some(CleanTopBarItem::StartLogo),
            Some(CleanTopBarItem::StartLogo)
        ));
        assert!(!TopBarState::accepts_click_release(
            Some(CleanTopBarItem::StartLogo),
            Some(CleanTopBarItem::MenuFiles)
        ));
        assert!(!TopBarState::accepts_click_release(None, None));
        assert!(!TopBarState::accepts_click_release(
            None,
            Some(CleanTopBarItem::StartLogo)
        ));
    }

    #[test]
    fn simple_top_bar_items_resolve_to_expected_host_commands() {
        let state = TopBarState::new();
        assert_eq!(
            state.host_command_for_item(&CleanTopBarItem::StartLogo),
            Some(TopBarPaneHostCommand::ShowStartMenu)
        );
        assert_eq!(
            state.host_command_for_item(&CleanTopBarItem::ActiveApp),
            Some(TopBarPaneHostCommand::SwitchTaskView)
        );
        assert_eq!(
            state.host_command_for_item(&CleanTopBarItem::MenuWindows),
            Some(TopBarPaneHostCommand::SwitchTaskView)
        );
        assert_eq!(
            state.host_command_for_item(&CleanTopBarItem::MenuFiles),
            Some(TopBarPaneHostCommand::OpenExplorer)
        );
        assert_eq!(
            state.host_command_for_item(&CleanTopBarItem::MenuStudio),
            Some(TopBarPaneHostCommand::OpenSettingsDock)
        );
        assert_eq!(
            state.host_command_for_item(&CleanTopBarItem::Search),
            Some(TopBarPaneHostCommand::Search)
        );
    }

    #[test]
    fn popover_click_router_preserves_control_center_navigation() {
        let mut state = TopBarState::new();
        match state.route_popover_click(&TopBarPopoverHit::WifiRow, 0.0) {
            TopBarPopoverClickRoute::Navigation(navigation) => {
                assert_eq!(navigation.page, ControlCenterPage::Wifi);
                assert_eq!(navigation.action, MacDockAction::TrayRefreshWifi);
            }
            other => panic!("expected Wi-Fi page navigation, got {other:?}"),
        }
    }

    #[test]
    fn popover_click_router_returns_settings_as_host_commands() {
        let mut state = TopBarState::new();
        match state.route_popover_click(&TopBarPopoverHit::OpenWifiSettings, 0.0) {
            TopBarPopoverClickRoute::HostCommand(TopBarPopoverHostCommand::OpenWifiSettings) => {}
            other => panic!("expected Wi-Fi settings host command, got {other:?}"),
        }
    }

    #[test]
    fn popover_click_router_keeps_media_transport_actions() {
        let mut state = TopBarState::new();
        assert!(matches!(
            state.route_popover_click(&TopBarPopoverHit::MediaPrev, 0.0),
            TopBarPopoverClickRoute::Action(MacDockAction::MediaPrev)
        ));
    }

    #[test]
    fn monitor_context_updates_only_when_identity_changes() {
        let mut pane = TopBarPane::new();
        let first = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        pane.set_monitor_context(first, true);
        assert_eq!(pane.monitor_rect.left, 0);
        assert_eq!(pane.monitor_rect.right, 1920);
        assert!(pane.is_primary);
        assert!(pane.dirty);

        pane.dirty = false;
        pane.set_monitor_context(first, true);
        assert!(!pane.dirty);

        let second = RECT {
            left: 1920,
            top: 0,
            right: 3840,
            bottom: 1080,
        };
        pane.set_monitor_context(second, false);
        assert_eq!(pane.monitor_rect.left, 1920);
        assert!(!pane.is_primary);
        assert!(pane.dirty);
    }
}



impl TopBarState {
    pub(super) fn tick_pane(
        &mut self,
        pane: &mut TopBarPane,
        hinst: HINSTANCE,
        graphics: &mut SharedGraphicsContext,
        backdrop: &mut MonitorBackdropCache,
        cfg: &AppConfig,
        pt: POINT,
        got_cursor: bool,
    ) {
        let monitor_rect = pane.monitor_rect;
        let is_primary = pane.is_primary;
        if !cfg.is_clean_top_bar_active() {
            pane.hide();
            return;
        }
        if !pane.ensure_window(
            hinst,
            cfg.menu_bar_only && is_primary,
        ) {
            return;
        }
        pane.update_dpi();
        let u = pane.dpi_u;
        let floating = cfg.resolved_clean_top_bar_floating();
        let bar_h_dip = cfg.top_bar_height_px.clamp(24, 42) as f32;
        let bar_reserve_px = if floating {
            ((bar_h_dip + 6.0) * u).round() as i32
        } else {
            (bar_h_dip * u).round() as i32
        };
        if self.should_hide_for_apps(pane, monitor_rect, cfg, bar_reserve_px, pt, got_cursor) {
            pane.hide();
            return;
        }
        let at_bottom = cfg.clean_top_bar_edge.is_bottom();
        let mon_w = (monitor_rect.right - monitor_rect.left).max(320);
        let bar_h = (bar_h_dip * u).round();
        let ch = if floating {
            ((bar_h_dip + 16.0) * u).round() as i32
        } else {
            ((bar_h_dip + 6.0) * u).round() as i32
        };
        let win_rect = if at_bottom {
            RECT {
                left: monitor_rect.left,
                top: monitor_rect.bottom - ch,
                right: monitor_rect.right,
                bottom: monitor_rect.bottom,
            }
        } else {
            RECT {
                left: monitor_rect.left,
                top: monitor_rect.top,
                right: monitor_rect.right,
                bottom: monitor_rect.top + ch,
            }
        };
        let bar_local = if floating {
            let pad_x = (10.0 * u).round();
            let edge_gap = (5.0 * u).round();
            let top_y = if at_bottom {
                (ch as f32 - edge_gap - bar_h).max(2.0 * u)
            } else {
                edge_gap
            };
            D2D_RECT_F {
                left: pad_x,
                top: top_y,
                right: (mon_w as f32 - pad_x).max(pad_x + 200.0 * u),
                bottom: top_y + bar_h,
            }
        } else {
            let top_y = if at_bottom { (ch as f32 - bar_h).max(0.0) } else { 0.0 };
            D2D_RECT_F {
                left: 0.0,
                top: top_y,
                right: mon_w as f32,
                bottom: top_y + bar_h,
            }
        };

        let clock_label = format_top_bar_clock(cfg);
        let fg_app = self.app_name();
        let net_is_wifi = !self.tray_wifi_name.eq_ignore_ascii_case("ethernet");
        let info_for_layout = CleanTopBarRenderInfo {
            fg_app_name: &fg_app,
            clock_label: &clock_label,
            vol_pct: self.tray_vol_pct,
            vol_muted: self.tray_vol_muted,
            net_connected: self.tray_wifi_on,
            net_wifi: net_is_wifi,
            net_strength: self.tray_wifi_signal,
            bat_pct: self.tray_bat_pct,
            bat_charging: self.tray_bat_charging,
            bat_saver: self.tray_bat_saver,
            hovered: pane.hovered,
            pressed: pane.pressed,
            floating,
            at_bottom,
        };
        let slots = layout_clean_top_bar_cfg(bar_local, &info_for_layout, cfg, u);

        // Update hover state when cursor is over this monitor's Top Bar
        let next_hov = if got_cursor
            && pt.x >= win_rect.left
            && pt.x <= win_rect.right
            && pt.y >= win_rect.top
            && pt.y <= win_rect.bottom
        {
            let lx = (pt.x - win_rect.left) as f32;
            let ly = (pt.y - win_rect.top) as f32;
            slots
                .iter()
                .find(|s| {
                    lx >= s.rect.left
                        && lx <= s.rect.right
                        && ly >= s.rect.top
                        && ly <= s.rect.bottom
                })
                .map(|s| s.item)
        } else {
            None
        };

        // Compact state hash so idle Top Bar performs 0 redraws (0% CPU)
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (cfg.tb_theme as u32).hash(&mut h);
        cfg.clean_top_bar_edge.as_str().hash(&mut h);
        cfg.clean_top_bar_style.as_str().hash(&mut h);
        cfg.clean_top_bar_desktop_only.hash(&mut h);
        cfg.top_bar_height_px.hash(&mut h);
        cfg.top_bar_opacity_pct.hash(&mut h);
        cfg.top_bar_custom_bg_rgb.hash(&mut h);
        cfg.top_bar_custom_text_rgb.hash(&mut h);
        cfg.top_bar_show_app_menu.hash(&mut h);
        cfg.top_bar_show_hidden.hash(&mut h);
        cfg.top_bar_show_sound.hash(&mut h);
        cfg.top_bar_show_wifi.hash(&mut h);
        cfg.top_bar_show_battery.hash(&mut h);
        cfg.top_bar_show_search.hash(&mut h);
        cfg.top_bar_show_cc.hash(&mut h);
        cfg.top_bar_show_clock.hash(&mut h);
        cfg.w_clock.show_time.hash(&mut h);
        cfg.w_clock.show_date.hash(&mut h);
        cfg.w_clock.show_seconds.hash(&mut h);
        cfg.w_clock.use_24h.hash(&mut h);
        cfg.w_tray.show_audio.hash(&mut h);
        cfg.w_tray.show_net.hash(&mut h);
        cfg.w_tray.show_battery.hash(&mut h);
        cfg.w_tray.show_hidden_chevron.hash(&mut h);
        cfg.tb_match_wallpaper.hash(&mut h);
        if cfg.tb_match_wallpaper {
            let wp_pal = effective_menu_bar_palette(cfg);
            wp_pal.accent.hash(&mut h);
            wp_pal.accent_light.hash(&mut h);
            wp_pal.glass_top.hash(&mut h);
            wp_pal.rim.hash(&mut h);
        }
        cfg.tint_alpha.hash(&mut h);
        cfg.w_apps.label_font_size_px.hash(&mut h);
        clock_label.hash(&mut h);
        fg_app.hash(&mut h);
        self.tray_vol_pct.hash(&mut h);
        self.tray_vol_muted.hash(&mut h);
        self.tray_wifi_on.hash(&mut h);
        self.tray_wifi_signal.hash(&mut h);
        self.tray_bat_pct.hash(&mut h);
        self.tray_bat_charging.hash(&mut h);
        self.tray_bat_saver.hash(&mut h);
        (next_hov.map(|x| x as u8)).hash(&mut h);
        (pane.pressed.map(|x| x as u8)).hash(&mut h);
        win_rect.left.hash(&mut h);
        win_rect.top.hash(&mut h);
        win_rect.right.hash(&mut h);
        win_rect.bottom.hash(&mut h);
        let sig = h.finish();

        pane.win_rect = win_rect;
        pane.bar_local = bar_local;
        pane.slots = slots;
        pane.hovered = next_hov;

        if pane.dirty || !pane.shown || pane.last_sig != sig {
            pane.last_sig = sig;
            pane.dirty = false;
            pane.render_and_present(
                hinst,
                graphics,
                self,
                backdrop,
                cfg,
            );
        }
    }
}

impl super::MacDockEngine {
    pub(super) fn render_top_popover(&mut self, cfg: &AppConfig) {
        self.menu_bar.render_popover(cfg);
    }
}

impl super::MacDockEngine {
    pub fn handle_top_bar_nchittest(&self, hwnd: HWND, sx: i32, sy: i32) -> LRESULT {
        self.menu_bar.top_bar.handle_nchittest(hwnd, sx, sy)
    }

    pub fn handle_top_bar_set_cursor(&self, hwnd: HWND) -> LRESULT {
        self.menu_bar.top_bar.handle_set_cursor(hwnd)
    }

    /// Compatibility adapter for combined-mode callers. The WndProc uses MenuBarEngine directly.
    pub fn handle_top_bar_mouse_move(&mut self, hwnd: HWND, cfg: &AppConfig) -> MacDockAction {
        let result = self.menu_bar.handle_pointer_move(hwnd, cfg);
        if result.mark_all_dirty {
            self.mark_dirty_paint();
        }
        result.action
    }

    /// Compatibility adapter for combined-mode callers. The WndProc uses MenuBarEngine directly.
    pub fn handle_top_bar_mouse_leave(&mut self, hwnd: HWND, cfg: &AppConfig) {
        self.menu_bar.handle_pointer_leave(hwnd, cfg);
    }

    /// Compatibility adapter for combined-mode callers. The WndProc uses MenuBarEngine directly.
    pub fn handle_top_bar_lbutton_down(
        &mut self,
        hwnd: HWND,
        lx: f32,
        ly: f32,
        cfg: &AppConfig,
    ) {
        self.menu_bar.handle_pointer_down(hwnd, lx, ly, cfg);
    }

    pub fn handle_top_bar_lbutton_up(&mut self, hwnd: HWND, lx: f32, ly: f32, cfg: &mut AppConfig) -> MacDockAction {
        if let Some(result) = self.menu_bar.handle_popover_pointer_up(hwnd, lx, ly, cfg) {
            if result.mark_all_dirty {
                self.mark_dirty_paint();
            }
            return result.action;
        }
        let Some(outcome) = self.menu_bar.handle_pane_pointer_up(hwnd, lx, ly, cfg) else {
            return MacDockAction::None;
        };
        match outcome {
            MenuBarPaneReleaseOutcome::Action(action) => action,
            MenuBarPaneReleaseOutcome::ShowEmptyDockMenu(point) => {
                self.show_empty_dock_menu(point, cfg)
            }
            MenuBarPaneReleaseOutcome::ToggleHiddenTrayOverflow { pane_hwnd, bar_spec } => {
                toggle_hidden_tray_overflow(
                    self.hinst,
                    pane_hwnd,
                    self.icon_notify_hwnd,
                    bar_spec,
                    self.glass_menu_theme(cfg),
                );
                MacDockAction::None
            }
        }
    }

    pub fn handle_popover_keydown(
        &mut self,
        hwnd: HWND,
        vk: u16,
        cfg: &AppConfig,
    ) -> MacDockAction {
        let result = self.menu_bar.top_bar.handle_popover_keydown(hwnd, vk);
        if result.render {
            self.render_top_popover(cfg);
        }
        result.action
    }

    pub fn handle_popover_char(&mut self, hwnd: HWND, ch_code: u32, cfg: &AppConfig) {
        if self.menu_bar.top_bar.handle_popover_char(hwnd, ch_code) {
            self.render_top_popover(cfg);
        }
    }

    /// Compatibility adapter for combined-mode callers. The WndProc uses MenuBarEngine directly.
    pub fn handle_top_bar_mouse_wheel(
        &mut self,
        hwnd: HWND,
        delta: i16,
        _sx: i32,
        _sy: i32,
        cfg: &mut AppConfig,
    ) -> MacDockAction {
        let result = self.menu_bar.handle_mouse_wheel(hwnd, delta, cfg);
        if result.mark_all_dirty {
            self.mark_dirty_paint();
        }
        result.action
    }

    pub fn handle_top_bar_rbutton_up(
        &mut self,
        hwnd: HWND,
        lx: f32,
        ly: f32,
        cfg: &mut AppConfig,
    ) -> MacDockAction {
        let Some(request) = self.menu_bar.context_menu_request(hwnd, lx, ly, cfg) else {
            return MacDockAction::None;
        };
        if request.open_start_menu {
            self.show_start_winx_menu(request.point, cfg)
        } else {
            self.show_empty_dock_menu(request.point, cfg)
        }
    }
}

impl super::MacDockEngine {
    pub fn owns_top_bar_hwnd(&self, hwnd: HWND) -> bool {
        self.menu_bar.top_bar.owns_hwnd(hwnd)
    }

    pub fn popover_hwnd(&self) -> HWND {
        self.menu_bar.top_bar.popover_hwnd()
    }

    pub fn hide_top_popover(&mut self) {
        self.menu_bar.top_bar.hide_popover();
    }

    pub fn refresh_open_popover_for_config(&mut self, cfg: &AppConfig) {
        self.menu_bar.refresh_open_popover_for_config(cfg);
    }

    pub fn handle_window_deactivate(&mut self, hwnd: HWND) {
        self.menu_bar.top_bar.handle_window_deactivate(hwnd);
    }
}

impl super::MacDockEngine {
    pub fn is_control_center_popover_open(&self) -> bool {
        self.menu_bar.top_bar.is_control_center_popover_open()
    }
}
