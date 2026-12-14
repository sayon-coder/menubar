use std::time::Instant;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap;

pub(super) struct MonitorBackdropCache {
    pub(super) key: String,
    pub(super) mtime: u64,
    pub(super) size: (u32, u32),
    pub(super) checked_at: Option<Instant>,
    pub(super) bitmap: Option<ID2D1Bitmap>,
}

impl MonitorBackdropCache {
    pub(super) fn new() -> Self {
        Self {
            key: String::new(),
            mtime: 0,
            size: (0, 0),
            checked_at: None,
            bitmap: None,
        }
    }

    pub(super) fn clear(&mut self) {
        self.key.clear();
        self.mtime = 0;
        self.size = (0, 0);
        self.checked_at = None;
        self.bitmap = None;
    }
}

pub(super) struct MonitorBackdropPane {
    pub(super) monitor_rect: RECT,
    pub(super) backdrop: MonitorBackdropCache,
}

impl MonitorBackdropPane {
    pub(super) fn new(monitor_rect: RECT) -> Self {
        Self {
            monitor_rect,
            backdrop: MonitorBackdropCache::new(),
        }
    }

    pub(super) fn clear(&mut self) {
        self.backdrop.clear();
    }
}
