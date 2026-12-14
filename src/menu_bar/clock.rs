use crate::config::AppConfig;
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::SystemInformation::GetLocalTime;

pub(super) fn format_top_bar_clock(cfg: &AppConfig) -> String {
    let st: SYSTEMTIME = unsafe { GetLocalTime() };
    let days = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let dow = days[(st.wDayOfWeek as usize).min(6)];
    let mon = months[st.wMonth.saturating_sub(1).min(11) as usize];
    let use_24h = cfg.w_clock.use_24h.unwrap_or(cfg.widgets_24h);
    let time_part = if use_24h {
        if cfg.w_clock.show_seconds {
            format!("{:02}:{:02}:{:02}", st.wHour, st.wMinute, st.wSecond)
        } else {
            format!("{:02}:{:02}", st.wHour, st.wMinute)
        }
    } else {
        let pm = st.wHour >= 12;
        let h12 = match st.wHour % 12 {
            0 => 12,
            h => h,
        };
        if cfg.w_clock.show_seconds {
            format!("{}:{:02}:{:02} {}", h12, st.wMinute, st.wSecond, if pm { "PM" } else { "AM" })
        } else {
            format!("{}:{:02} {}", h12, st.wMinute, if pm { "PM" } else { "AM" })
        }
    };
    if cfg.w_clock.show_date {
        format!("{} {} {:02}  {}", dow, mon, st.wDay, time_part)
    } else {
        time_part
    }
}


/// Resolves the menu bar clock's font size from its persisted scale and the monitor DPI.
pub(super) fn menu_bar_clock_font_px(cfg: &AppConfig, dpi_u: f32) -> f32 {
    let icon_scale = (cfg.mac_dock_icon_size.clamp(24, 96) as f32 / 36.0).clamp(0.75, 2.25);
    let base_pt = 11.5
        * icon_scale
        * (cfg.w_clock.font_scale_pct.clamp(75, 135) as f32 / 100.0);
    (base_pt * dpi_u).clamp(8.5, 42.0)
}
