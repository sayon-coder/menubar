//! Inert compatibility surface for controller paths shared with the former Taskbar Styler.
//! AutumnBar does not style, hide, or inject into the native Windows taskbar.
use windows::Win32::Foundation::{HINSTANCE, HWND};
use crate::config::AppConfig;
#[derive(Debug, Default)]
pub struct TaskbarStyler { pub tap_connected: bool }
impl TaskbarStyler {
 pub fn new_menu_bar_mode(_hinst: HINSTANCE) -> Self { Self { tap_connected: false } }
 pub fn is_glass_or_blur_hwnd(&self,_hwnd:HWND)->(bool,bool){(false,false)}
 pub fn tracked_tray_hwnd(&self)->HWND{HWND::default()}
 pub fn bar_geometry_changed(&self)->bool{false}
 pub fn invalidate_cache(&mut self){}
 pub fn hide_overlays(&mut self){}
 pub fn apply_async_pills(&mut self,_cfg:&AppConfig)->bool{false}
 pub fn on_tap_connected(&mut self,_cfg:&AppConfig){}
 pub fn sync_taskbar(&mut self,_cfg:&AppConfig,_force_apply:bool){}
 pub fn note_tap_ready(&mut self){}
 pub fn invalidate_for_layout_change(&mut self){}
 pub fn ensure_zorder_only(&mut self,_cfg:&AppConfig){}
 pub fn request_pill_remeasure(&mut self,_cfg:&AppConfig,_flush_dwm_if_settled:bool){}
 pub fn is_viz_hover_active(&self)->bool{false}
 pub fn has_viz_decay(&self)->bool{false}
 pub fn tick_visualizer(&mut self,_cfg:&AppConfig,_raw_bands:&[f32;12]){}
 pub fn is_settled(&self,_cfg:&AppConfig)->bool{true}
 pub fn is_tap_connecting(&self)->bool{false}
 pub fn has_dwm_refreshed(&self,_cfg:&AppConfig)->bool{true}
 pub fn on_display_change(&mut self){}
 pub fn invalidate_style_only(&mut self){}
 pub fn deactivate_tap_for_dock(&mut self){}
 pub fn clear_shared_tap_only(&mut self){}
 pub fn cleanup(&mut self){}
 pub fn needs_explorer_restart(&self)->bool{false}
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn menu_bar_mode_compatibility_shell_is_inert(){
  let mut value=TaskbarStyler::new_menu_bar_mode(HINSTANCE::default());
  let cfg=AppConfig::default();
  assert!(!value.tap_connected);
  assert_eq!(value.is_glass_or_blur_hwnd(HWND::default()),(false,false));
  assert!(value.tracked_tray_hwnd().0.is_null());
  assert!(!value.bar_geometry_changed());
  assert!(!value.is_viz_hover_active());
  assert!(!value.has_viz_decay());
  assert!(!value.is_tap_connecting());
  assert!(value.is_settled(&cfg));
  assert!(value.has_dwm_refreshed(&cfg));
  assert!(!value.apply_async_pills(&cfg));
  value.invalidate_cache(); value.hide_overlays(); value.sync_taskbar(&cfg,true); value.cleanup();
 }
}
