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
