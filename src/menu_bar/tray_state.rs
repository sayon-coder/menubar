use std::sync::atomic::{AtomicBool, Ordering};

pub(super) static TRAY_OVERFLOW_SUMMONING: AtomicBool = AtomicBool::new(false);
pub(super) static TRAY_OVERFLOW_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn is_tray_overflow_active() -> bool {
    TRAY_OVERFLOW_SUMMONING.load(Ordering::SeqCst)
        || TRAY_OVERFLOW_ACTIVE.load(Ordering::SeqCst)
}
