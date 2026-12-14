use crate::config::MacDockEdge;
use crate::system_media::ProjectTopology;
use windows::Win32::Foundation::RECT;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MacDockAction {
    None,
    OpenSettingsDock,
    ConfigUpdated,
    TraySetVolume(u8),
    TrayToggleMute,
    TrayToggleWifi,
    TrayRefreshWifi,
    TrayConnectWifi {
        ssid: String,
        profile_name: String,
        password: Option<String>,
        auth_kind: u8,
    },
    TrayDisconnectWifi,
    TrayToggleBt,
    TrayRefreshBt,
    TrayToggleBtDevice {
        name: String,
        address: u64,
        connect: bool,
    },
    TrayToggleHotspot,
    TrayToggleAirplane,
    TrayToggleNightLight,
    TrayToggleEnergySaver,
    TrayToggleNearby,
    TrayToggleCaptions,
    TrayOpenCast,
    TrayOpenProject,
    TraySetProjectTopology(ProjectTopology),
    TraySetAudioOutput(String),
    TraySetBrightness(u8),
    MediaPrev,
    MediaPlayPause,
    MediaNext,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct TrayAnimState {
    pub vol_display: f32,
    pub vol_target: f32,
    pub vol_pulse_t: f32,
    pub vol_dir: i8,
    pub vol_badge_ttl: f32,
    pub mute_mix: f32,
    pub audio_vu: [f32; 4],

    pub net_pulse_t: f32,
    pub net_signal_display: f32,
    pub net_signal_target: f32,
}

impl Default for TrayAnimState {
    fn default() -> Self {
        Self {
            vol_display: 0.5,
            vol_target: 0.5,
            vol_pulse_t: 1.0,
            vol_dir: 0,
            vol_badge_ttl: 0.0,
            mute_mix: 0.0,
            audio_vu: [0.0; 4],
            net_pulse_t: 1.0,
            net_signal_display: 0.85,
            net_signal_target: 0.85,
        }
    }
}

impl TrayAnimState {
    pub fn seed_volume(&mut self, vol_pct: u8, muted: bool) {
        let lvl = if muted { 0.0 } else { (vol_pct as f32 / 100.0).clamp(0.0, 1.0) };
        self.vol_display = lvl;
        self.vol_target = lvl;
        self.mute_mix = if muted { 1.0 } else { 0.0 };
    }

    pub fn on_volume_change(
        &mut self,
        prev_pct: u8,
        new_pct: u8,
        prev_muted: bool,
        new_muted: bool,
        show_badge: bool,
    ) {
        self.vol_target = if new_muted {
            0.0
        } else {
            (new_pct as f32 / 100.0).clamp(0.0, 1.0)
        };
        self.vol_dir = if prev_muted != new_muted {
            0
        } else if new_pct > prev_pct {
            1
        } else {
            -1
        };
        self.vol_pulse_t = 0.0;
        if show_badge {
            self.vol_badge_ttl = 1.45;
        }
    }

    pub fn seed_net(&mut self, wifi_on: bool, signal_pct: u8) {
        let tgt = if wifi_on {
            (signal_pct as f32 / 100.0).clamp(0.18, 1.0)
        } else {
            0.0
        };
        self.net_signal_display = tgt;
        self.net_signal_target = tgt;
    }

    pub fn on_net_change(&mut self, wifi_on: bool, signal_pct: u8, trigger_pulse: bool) {
        self.net_signal_target = if wifi_on {
            (signal_pct as f32 / 100.0).clamp(0.18, 1.0)
        } else {
            0.0
        };
        if trigger_pulse {
            self.net_pulse_t = 0.0;
        }
    }

    pub fn update_audio_vu(&mut self, raw_bands: &[f32; 12]) {
        for g in 0..4 {
            let base = g * 3;
            let avg = (raw_bands[base].max(0.0)
                + raw_bands[base + 1].max(0.0)
                + raw_bands[base + 2].max(0.0))
                / 3.0;
            let tgt = avg.clamp(0.0, 1.0);
            if tgt > self.audio_vu[g] {
                self.audio_vu[g] = self.audio_vu[g] * 0.30 + tgt * 0.70;
            } else {
                let next = self.audio_vu[g] * 0.72 + tgt * 0.28;
                self.audio_vu[g] = if next < 0.008 { 0.0 } else { next };
            }
        }
    }

    pub fn has_audio_vu_energy(&self) -> bool {
        self.audio_vu.iter().any(|&v| v > 0.012)
    }


}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TrayBarSpec {
    pub anchor_rect: RECT,
    pub shelf_rect: RECT,
    pub edge: MacDockEdge,
    pub base_icon_px: f32,
    pub corner_radius_px: f32,
    pub dpi_u: f32,
}
