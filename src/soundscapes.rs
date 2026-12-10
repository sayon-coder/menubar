//! Legacy soundscape setting values kept only for configuration-file compatibility.
//!
//! Audio playback has been removed from AutumnBar. These enum values are retained so
//! existing config.ini files can still be read without losing unrelated user settings.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum SoundscapeTrack {
    Off = 0,
    AutoScene = 1,
    RainOnGlass = 2,
    CozyCampfire = 3,
    NightForestWind = 4,
    GhibliFeltPiano = 5,
    LofiRainRhodes = 6,
    SakuraKotoGarden = 7,
    StarlightDrift = 8,
    CoastalDuskPiano = 9,
    CustomFile = 10,
}

impl Default for SoundscapeTrack {
    fn default() -> Self {
        Self::Off
    }
}

impl SoundscapeTrack {
    #[allow(dead_code)]
    pub const ALL: [SoundscapeTrack; 10] = [
        Self::Off,
        Self::AutoScene,
        Self::RainOnGlass,
        Self::CozyCampfire,
        Self::NightForestWind,
        Self::GhibliFeltPiano,
        Self::LofiRainRhodes,
        Self::SakuraKotoGarden,
        Self::StarlightDrift,
        Self::CoastalDuskPiano,
    ];

    #[allow(dead_code)]
    pub const ALL_WITH_CUSTOM: [SoundscapeTrack; 11] = [
        Self::Off,
        Self::AutoScene,
        Self::RainOnGlass,
        Self::CozyCampfire,
        Self::NightForestWind,
        Self::GhibliFeltPiano,
        Self::LofiRainRhodes,
        Self::SakuraKotoGarden,
        Self::StarlightDrift,
        Self::CoastalDuskPiano,
        Self::CustomFile,
    ];

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::AutoScene => "Scene Sync",
            Self::RainOnGlass => "Soft Rain",
            Self::CozyCampfire => "Warm Hearth",
            Self::NightForestWind => "Night Breeze",
            Self::GhibliFeltPiano => "Ghibli Piano",
            Self::LofiRainRhodes => "Lo-Fi Rhodes",
            Self::SakuraKotoGarden => "Sakura Koto",
            Self::StarlightDrift => "Starlight Drift",
            Self::CoastalDuskPiano => "Coastal Piano",
            Self::CustomFile => "Custom Music",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::AutoScene => "auto_scene",
            Self::RainOnGlass => "rain_on_glass",
            Self::CozyCampfire => "cozy_campfire",
            Self::NightForestWind => "night_forest_wind",
            Self::GhibliFeltPiano => "ghibli_felt_piano",
            Self::LofiRainRhodes => "lofi_rain_rhodes",
            Self::SakuraKotoGarden => "sakura_koto_garden",
            Self::StarlightDrift => "starlight_drift",
            Self::CoastalDuskPiano => "coastal_dusk_piano",
            Self::CustomFile => "custom_file",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" | "auto_scene" | "scene_sync" => Self::AutoScene,
            "rain" | "rain_on_glass" | "soft_rain" => Self::RainOnGlass,
            "campfire" | "cozy_campfire" | "warm_hearth" => Self::CozyCampfire,
            "wind" | "night_wind" | "night_forest_wind" | "night_breeze" => Self::NightForestWind,
            "ghibli" | "ghibli_felt_piano" | "ghibli_piano" => Self::GhibliFeltPiano,
            "lofi" | "lofi_rain_rhodes" | "konbini" | "midnight_konbini" => Self::LofiRainRhodes,
            "koto" | "sakura_koto_garden" | "kyoto" | "kyoto_chimes" | "tourbillon"
            | "tourbillon_tick" => Self::SakuraKotoGarden,
            "starlight" | "starlight_drift" | "space" | "deep_space_drone" => Self::StarlightDrift,
            "coastal" | "coastal_dusk_piano" | "lighthouse" | "stormy_lighthouse" => {
                Self::CoastalDuskPiano
            }
            "custom" | "custom_file" | "custom_music" => Self::CustomFile,
            _ => Self::Off,
        }
    }

    #[allow(dead_code)]
    pub fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::AutoScene,
            2 => Self::RainOnGlass,
            3 => Self::CozyCampfire,
            4 => Self::NightForestWind,
            5 => Self::GhibliFeltPiano,
            6 => Self::LofiRainRhodes,
            7 => Self::SakuraKotoGarden,
            8 => Self::StarlightDrift,
            9 => Self::CoastalDuskPiano,
            10 => Self::CustomFile,
            _ => Self::Off,
        }
    }

    #[allow(dead_code)]
    pub fn next_cycle(self) -> Self {
        let index = Self::ALL_WITH_CUSTOM.iter().position(|&track| track == self).unwrap_or(0);
        Self::ALL_WITH_CUSTOM[(index + 1) % Self::ALL_WITH_CUSTOM.len()]
    }
}
