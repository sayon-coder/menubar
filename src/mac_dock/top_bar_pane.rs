use super::*;

pub(super) struct TopBarPane {
    pub(super) hwnd: HWND,
    pub(super) shell_hook_registered: bool,
    pub(super) surface: DibSurface,
    pub(super) backdrop: LiquidBackdropWindow,
    pub(super) win_rect: RECT,
    pub(super) last_win_rect: RECT,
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
        mon_rect: RECT,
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
                mon_rect.left,
                mon_rect.top,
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
}

impl super::MacDockEngine {
    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn paint_top_bar_surface(
        &self,
        pane: &DockMonitorPane,
        cw: i32,
        ch: i32,
        info: &CleanTopBarRenderInfo<'_>,
        cfg: &AppConfig,
        pal: &ThemePalette,
        u: f32,
        live_hw_blur: bool,
    ) -> bool {
        let Some(ref rt) = self.dc_rt else {
            return false;
        };
        let rc = RECT {
            left: 0,
            top: 0,
            right: cw,
            bottom: ch,
        };
        if rt.BindDC(pane.top_bar.surface.mem_dc, &rc).is_err() {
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
            pane.backdrop_bmp.as_ref().map(|bmp| DockBackdropCtx {
                bmp: bmp.clone(),
                bmp_w: pane.backdrop_size.0.max(1) as f32,
                bmp_h: pane.backdrop_size.1.max(1) as f32,
                mon_left: pane.mon_rect.left as f32,
                mon_top: pane.mon_rect.top as f32,
                mon_w: (pane.mon_rect.right - pane.mon_rect.left).max(1) as f32,
                mon_h: (pane.mon_rect.bottom - pane.mon_rect.top).max(1) as f32,
                canvas_left: pane.top_bar.win_rect.left as f32,
                canvas_top: pane.top_bar.win_rect.top as f32,
            })
        } else {
            None
        };
        let _guard = bind_active_dock_backdrop_full(backdrop_ctx, live_hw_blur, cfg.tint_alpha, 100);

        let br_opt = self
            .solid_brush
            .clone()
            .or_else(|| rt.CreateSolidColorBrush(&rgba(255, 255, 255, 1.0), None).ok());
        if let (Some(br), Some(tf_b), Some(tf_r)) = (
            br_opt,
            self.tf_top_bold.as_ref().or(self.tf_tip.as_ref()),
            self.tf_top_reg.as_ref().or(self.tf_tip.as_ref()),
        ) {
            draw_clean_top_bar(
                rt,
                self.d2d.as_ref(),
                &br,
                tf_b,
                tf_r,
                pane.top_bar.bar_local,
                &pane.top_bar.slots,
                info,
                cfg,
                pal,
                u,
            );
        }
        rt.EndDraw(None, None).is_ok()
    }
}
