//! Serializable, data-only extended-widget preferences retained for config migration.

use crate::config::{AppConfig, ClockAlign, ClockElemTransform, TaskbarVizStyle};

pub const EXT_WIDGET_COUNT: usize = 14;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum ExtWidgetId {
    Weather = 0,
    SearchBar = 1,
    Greeting = 2,
    Network = 3,
    Gpu = 4,
    AudioSwitcher = 5,
    Notes = 6,
    Calendar = 7,
    Pomodoro = 8,
    WorldClock = 9,
    Clipboard = 10,
    Drives = 11,
    Processes = 12,
    RecycleBin = 13,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GalleryCategory {
    All,
    CoreMedia,
    WeatherSearch,
    Productivity,
    HardwareSys,
}

impl GalleryCategory {
    pub const ALL: [GalleryCategory; 5] = [
        GalleryCategory::All,
        GalleryCategory::CoreMedia,
        GalleryCategory::WeatherSearch,
        GalleryCategory::Productivity,
        GalleryCategory::HardwareSys,
    ];

    pub fn label(self) -> &'static str {
        match self {
            GalleryCategory::All => "All Widgets (19)",
            GalleryCategory::CoreMedia => "Core & Media (5)",
            GalleryCategory::WeatherSearch => "Weather & Search (3)",
            GalleryCategory::Productivity => "Productivity (5)",
            GalleryCategory::HardwareSys => "Hardware & System (6)",
        }
    }
}

impl ExtWidgetId {
    pub const ALL: [ExtWidgetId; EXT_WIDGET_COUNT] = [
        ExtWidgetId::Weather,
        ExtWidgetId::SearchBar,
        ExtWidgetId::Greeting,
        ExtWidgetId::Network,
        ExtWidgetId::Gpu,
        ExtWidgetId::AudioSwitcher,
        ExtWidgetId::Notes,
        ExtWidgetId::Calendar,
        ExtWidgetId::Pomodoro,
        ExtWidgetId::WorldClock,
        ExtWidgetId::Clipboard,
        ExtWidgetId::Drives,
        ExtWidgetId::Processes,
        ExtWidgetId::RecycleBin,
    ];

    pub fn idx(self) -> usize {
        self as usize
    }

    pub fn from_idx(i: usize) -> Option<Self> {
        Self::ALL.get(i).copied()
    }

    pub fn title(self) -> &'static str {
        match self {
            ExtWidgetId::Weather => "Live Weather & Forecast",
            ExtWidgetId::SearchBar => "Desktop Search Bar",
            ExtWidgetId::Greeting => "Daily Greeting & Quote",
            ExtWidgetId::Network => "Network Speedometer",
            ExtWidgetId::Gpu => "GPU & Gaming Telemetry",
            ExtWidgetId::AudioSwitcher => "Audio Output Switcher",
            ExtWidgetId::Notes => "Sticky Notes & To-Do",
            ExtWidgetId::Calendar => "Monthly Calendar & Agenda",
            ExtWidgetId::Pomodoro => "Pomodoro Focus Timer",
            ExtWidgetId::WorldClock => "Multi-Timezone World Clock",
            ExtWidgetId::Clipboard => "Clipboard History Pill",
            ExtWidgetId::Drives => "Drive & Storage Rings",
            ExtWidgetId::Processes => "Top Process Killer",
            ExtWidgetId::RecycleBin => "Trash & Recycle Cleaner",
        }
    }

    pub fn short_title(self) -> &'static str {
        match self {
            ExtWidgetId::Weather => "Weather",
            ExtWidgetId::SearchBar => "Search Bar",
            ExtWidgetId::Greeting => "Daily Quote",
            ExtWidgetId::Network => "Network Speed",
            ExtWidgetId::Gpu => "GPU Telemetry",
            ExtWidgetId::AudioSwitcher => "Audio Switcher",
            ExtWidgetId::Notes => "Sticky Notes",
            ExtWidgetId::Calendar => "Calendar",
            ExtWidgetId::Pomodoro => "Pomodoro",
            ExtWidgetId::WorldClock => "World Clock",
            ExtWidgetId::Clipboard => "Clipboard",
            ExtWidgetId::Drives => "Disk Drives",
            ExtWidgetId::Processes => "Process Killer",
            ExtWidgetId::RecycleBin => "Recycle Bin",
        }
    }

    pub fn category(self) -> GalleryCategory {
        match self {
            ExtWidgetId::Weather | ExtWidgetId::SearchBar | ExtWidgetId::Greeting => {
                GalleryCategory::WeatherSearch
            }
            ExtWidgetId::Notes
            | ExtWidgetId::Calendar
            | ExtWidgetId::Pomodoro
            | ExtWidgetId::WorldClock
            | ExtWidgetId::Clipboard => GalleryCategory::Productivity,
            ExtWidgetId::Network
            | ExtWidgetId::Gpu
            | ExtWidgetId::AudioSwitcher
            | ExtWidgetId::Drives
            | ExtWidgetId::Processes
            | ExtWidgetId::RecycleBin => GalleryCategory::HardwareSys,
        }
    }

    pub fn default_pos(self) -> (i32, i32) {
        match self {
            ExtWidgetId::Weather => (58, 300),
            ExtWidgetId::SearchBar => (392, 36),
            ExtWidgetId::Greeting => (392, 98),
            ExtWidgetId::Network => (58, 460),
            ExtWidgetId::Gpu => (58, 590),
            ExtWidgetId::AudioSwitcher => (920, 36),
            ExtWidgetId::Notes => (392, 178),
            ExtWidgetId::Calendar => (392, 366),
            ExtWidgetId::Pomodoro => (392, 574),
            ExtWidgetId::WorldClock => (666, 178),
            ExtWidgetId::Clipboard => (666, 596),
            ExtWidgetId::Drives => (666, 314),
            ExtWidgetId::Processes => (666, 452),
            ExtWidgetId::RecycleBin => (920, 166),
        }
    }

    pub fn base_size(self, compact: bool) -> (f32, f32) {
        let (w, h): (f32, f32) = match self {
            ExtWidgetId::Weather => (310.0, 142.0),
            ExtWidgetId::SearchBar => (440.0, 50.0),
            ExtWidgetId::Greeting => (440.0, 66.0),
            ExtWidgetId::Network => (310.0, 112.0),
            ExtWidgetId::Gpu => (310.0, 112.0),
            ExtWidgetId::AudioSwitcher => (336.0, 114.0),
            ExtWidgetId::Notes => (256.0, 172.0),
            ExtWidgetId::Calendar => (256.0, 192.0),
            ExtWidgetId::Pomodoro => (256.0, 128.0),
            ExtWidgetId::WorldClock => (238.0, 122.0),
            ExtWidgetId::Clipboard => (238.0, 114.0),
            ExtWidgetId::Drives => (238.0, 122.0),
            ExtWidgetId::Processes => (238.0, 128.0),
            ExtWidgetId::RecycleBin => (336.0, 92.0),
        };
        if compact {
            (w * 0.92, (h * 0.82).max(42.0))
        } else {
            (w, h)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExtThemeFolder {
    Horology,
    RealisticMaterials,
    InteractiveElements,
    GlassMinimal,
    CyberEditorial,
    All,
}

impl ExtThemeFolder {
    pub fn label(self) -> &'static str {
        match self {
            ExtThemeFolder::Horology => "Photorealistic Horology (10)",
            ExtThemeFolder::RealisticMaterials => "Realistic (12)",
            ExtThemeFolder::InteractiveElements => "Interactive Physics (6)",
            ExtThemeFolder::GlassMinimal => "Glass & Minimal (4)",
            ExtThemeFolder::CyberEditorial => "Cyber & Editorial (3)",
            ExtThemeFolder::All => "All Themes (35)",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExtWidgetTheme {
    // 10 Photorealistic Haute Horlogerie Bespoke Instrument Themes
    HoroRoyalOak,
    HoroPatekMoon,
    HoroTourbillonGold,
    HoroDaytonaCeramic,
    HoroSubmarinerEmerald,
    HoroIwcTitanium,
    HoroBreguetPorcelain,
    HoroForgedCarbon,
    HoroWalnutRegulator,
    HoroSapphireObsidian,
    // 12 Realistic Materials, Water & Calm PBR Themes
    CrystalWater,
    RainWindowGlass,
    BrushedTitanium,
    WarmHiFiBrass,
    AbyssalTrench,
    GlacierIce,
    SaddleLeather,
    ZenCalmMist,
    CarbonStealth,
    GoldenHourHorizon,
    SwissChronograph,
    CarraraMarble,
    // Interactive Physics (6)
    WinterSnow,
    HearthFire,
    LiquidWater,
    SakuraWind,
    CosmicLens,
    TeslaPlasma,
    // Glass & Minimal (4) + Cyber & Editorial (3)
    AutumnCrystal,
    NordicMinimal,
    FloatingIsland,
    CelestialSunDial,
    EditorialSerif,
    CyberHud,
    NeonMatrix,
}

impl ExtWidgetTheme {
    pub const ALL: [ExtWidgetTheme; 35] = [
        ExtWidgetTheme::HoroRoyalOak,
        ExtWidgetTheme::HoroPatekMoon,
        ExtWidgetTheme::HoroTourbillonGold,
        ExtWidgetTheme::HoroDaytonaCeramic,
        ExtWidgetTheme::HoroSubmarinerEmerald,
        ExtWidgetTheme::HoroIwcTitanium,
        ExtWidgetTheme::HoroBreguetPorcelain,
        ExtWidgetTheme::HoroForgedCarbon,
        ExtWidgetTheme::HoroWalnutRegulator,
        ExtWidgetTheme::HoroSapphireObsidian,
        ExtWidgetTheme::CrystalWater,
        ExtWidgetTheme::RainWindowGlass,
        ExtWidgetTheme::BrushedTitanium,
        ExtWidgetTheme::WarmHiFiBrass,
        ExtWidgetTheme::AbyssalTrench,
        ExtWidgetTheme::GlacierIce,
        ExtWidgetTheme::SaddleLeather,
        ExtWidgetTheme::ZenCalmMist,
        ExtWidgetTheme::CarbonStealth,
        ExtWidgetTheme::GoldenHourHorizon,
        ExtWidgetTheme::SwissChronograph,
        ExtWidgetTheme::CarraraMarble,
        ExtWidgetTheme::WinterSnow,
        ExtWidgetTheme::HearthFire,
        ExtWidgetTheme::LiquidWater,
        ExtWidgetTheme::SakuraWind,
        ExtWidgetTheme::CosmicLens,
        ExtWidgetTheme::TeslaPlasma,
        ExtWidgetTheme::AutumnCrystal,
        ExtWidgetTheme::NordicMinimal,
        ExtWidgetTheme::FloatingIsland,
        ExtWidgetTheme::CelestialSunDial,
        ExtWidgetTheme::EditorialSerif,
        ExtWidgetTheme::CyberHud,
        ExtWidgetTheme::NeonMatrix,
    ];

    pub const HOROLOGY_FOLDER: [ExtWidgetTheme; 10] = [
        ExtWidgetTheme::HoroRoyalOak,
        ExtWidgetTheme::HoroPatekMoon,
        ExtWidgetTheme::HoroTourbillonGold,
        ExtWidgetTheme::HoroDaytonaCeramic,
        ExtWidgetTheme::HoroSubmarinerEmerald,
        ExtWidgetTheme::HoroIwcTitanium,
        ExtWidgetTheme::HoroBreguetPorcelain,
        ExtWidgetTheme::HoroForgedCarbon,
        ExtWidgetTheme::HoroWalnutRegulator,
        ExtWidgetTheme::HoroSapphireObsidian,
    ];

    pub const REALISTIC_FOLDER: [ExtWidgetTheme; 12] = [
        ExtWidgetTheme::CrystalWater,
        ExtWidgetTheme::RainWindowGlass,
        ExtWidgetTheme::BrushedTitanium,
        ExtWidgetTheme::WarmHiFiBrass,
        ExtWidgetTheme::AbyssalTrench,
        ExtWidgetTheme::GlacierIce,
        ExtWidgetTheme::SaddleLeather,
        ExtWidgetTheme::ZenCalmMist,
        ExtWidgetTheme::CarbonStealth,
        ExtWidgetTheme::GoldenHourHorizon,
        ExtWidgetTheme::SwissChronograph,
        ExtWidgetTheme::CarraraMarble,
    ];

    pub fn horology_theme(self) -> Option<crate::horology_config::HorologyTheme> {
        use crate::horology_config::HorologyTheme;
        match self {
            ExtWidgetTheme::HoroRoyalOak => Some(HorologyTheme::RoyalOakSteel),
            ExtWidgetTheme::HoroPatekMoon => Some(HorologyTheme::PatekMoonphase),
            ExtWidgetTheme::HoroTourbillonGold => Some(HorologyTheme::TourbillonGold),
            ExtWidgetTheme::HoroDaytonaCeramic => Some(HorologyTheme::DaytonaCeramic),
            ExtWidgetTheme::HoroSubmarinerEmerald => Some(HorologyTheme::SubmarinerEmerald),
            ExtWidgetTheme::HoroIwcTitanium => Some(HorologyTheme::IwcPilotTitanium),
            ExtWidgetTheme::HoroBreguetPorcelain => Some(HorologyTheme::BreguetPorcelain),
            ExtWidgetTheme::HoroForgedCarbon => Some(HorologyTheme::ForgedCarbonMoto),
            ExtWidgetTheme::HoroWalnutRegulator => Some(HorologyTheme::WalnutRegulator),
            ExtWidgetTheme::HoroSapphireObsidian => Some(HorologyTheme::SapphireObsidian),
            _ => None,
        }
    }

    pub fn pbr_material(self) -> Option<crate::realistic_pbr::PbrMaterial> {
        use crate::realistic_pbr::PbrMaterial;
        match self {
            ExtWidgetTheme::CrystalWater => Some(PbrMaterial::CalmOceanLagoon),
            ExtWidgetTheme::RainWindowGlass => Some(PbrMaterial::RainyWindowpane),
            ExtWidgetTheme::BrushedTitanium => Some(PbrMaterial::BrushedTitanium),
            ExtWidgetTheme::WarmHiFiBrass | ExtWidgetTheme::SwissChronograph => {
                Some(PbrMaterial::VintageWalnutBrass)
            }
            ExtWidgetTheme::AbyssalTrench => Some(PbrMaterial::DeepAbyssalTrench),
            ExtWidgetTheme::GlacierIce => Some(PbrMaterial::NordicGlacialIce),
            ExtWidgetTheme::SaddleLeather => Some(PbrMaterial::ExecutiveLeatherLinen),
            ExtWidgetTheme::ZenCalmMist => Some(PbrMaterial::AlpineForestMist),
            ExtWidgetTheme::CarbonStealth => Some(PbrMaterial::IndustrialCarbonSteel),
            ExtWidgetTheme::GoldenHourHorizon => Some(PbrMaterial::GoldenHourHorizon),
            ExtWidgetTheme::CarraraMarble => Some(PbrMaterial::CarraraMarbleGold),
            _ => None,
        }
    }

    pub fn is_realistic_interactive(self) -> bool {
        self.horology_theme().is_some() || self.pbr_material().is_some()
    }

    pub fn has_idle_motion(self) -> bool {
        matches!(
            self,
            ExtWidgetTheme::WinterSnow
                | ExtWidgetTheme::HearthFire
                | ExtWidgetTheme::LiquidWater
                | ExtWidgetTheme::SakuraWind
                | ExtWidgetTheme::CosmicLens
                | ExtWidgetTheme::TeslaPlasma
        ) || self
            .horology_theme()
            .map(|h| h.has_idle_motion())
            .unwrap_or(false)
            || self
                .pbr_material()
                .map(|m| m.has_ambient_idle_motion())
                .unwrap_or(false)
    }

    pub const INTERACTIVE_FOLDER: [ExtWidgetTheme; 6] = [
        ExtWidgetTheme::WinterSnow,
        ExtWidgetTheme::HearthFire,
        ExtWidgetTheme::LiquidWater,
        ExtWidgetTheme::SakuraWind,
        ExtWidgetTheme::CosmicLens,
        ExtWidgetTheme::TeslaPlasma,
    ];

    pub const GLASS_FOLDER: [ExtWidgetTheme; 4] = [
        ExtWidgetTheme::AutumnCrystal,
        ExtWidgetTheme::NordicMinimal,
        ExtWidgetTheme::FloatingIsland,
        ExtWidgetTheme::CelestialSunDial,
    ];

    pub const CYBER_FOLDER: [ExtWidgetTheme; 3] = [
        ExtWidgetTheme::EditorialSerif,
        ExtWidgetTheme::CyberHud,
        ExtWidgetTheme::NeonMatrix,
    ];

    pub fn in_folder(folder: ExtThemeFolder) -> &'static [ExtWidgetTheme] {
        match folder {
            ExtThemeFolder::Horology => &Self::HOROLOGY_FOLDER,
            ExtThemeFolder::RealisticMaterials => &Self::REALISTIC_FOLDER,
            ExtThemeFolder::InteractiveElements => &Self::INTERACTIVE_FOLDER,
            ExtThemeFolder::GlassMinimal => &Self::GLASS_FOLDER,
            ExtThemeFolder::CyberEditorial => &Self::CYBER_FOLDER,
            ExtThemeFolder::All => &Self::ALL,
        }
    }

    pub fn as_str(self) -> &'static str {
        if let Some(ht) = self.horology_theme() {
            return ht.as_str();
        }
        match self {
            ExtWidgetTheme::CrystalWater => "crystal_water",
            ExtWidgetTheme::RainWindowGlass => "rain_window",
            ExtWidgetTheme::ZenCalmMist => "zen_calm_mist",
            ExtWidgetTheme::BrushedTitanium => "brushed_titanium",
            ExtWidgetTheme::WarmHiFiBrass => "warm_hifi_brass",
            ExtWidgetTheme::AbyssalTrench => "abyssal_trench",
            ExtWidgetTheme::GlacierIce => "glacier_ice",
            ExtWidgetTheme::GoldenHourHorizon => "golden_hour_horizon",
            ExtWidgetTheme::SwissChronograph => "swiss_chronograph",
            ExtWidgetTheme::SaddleLeather => "saddle_leather",
            ExtWidgetTheme::CarbonStealth => "carbon_stealth",
            ExtWidgetTheme::CarraraMarble => "carrara_marble",
            ExtWidgetTheme::WinterSnow => "winter_snow",
            ExtWidgetTheme::HearthFire => "hearth_fire",
            ExtWidgetTheme::LiquidWater => "liquid_water",
            ExtWidgetTheme::SakuraWind => "sakura_wind",
            ExtWidgetTheme::CosmicLens => "cosmic_lens",
            ExtWidgetTheme::TeslaPlasma => "tesla_plasma",
            ExtWidgetTheme::AutumnCrystal => "autumn_crystal",
            ExtWidgetTheme::NordicMinimal => "nordic_minimal",
            ExtWidgetTheme::FloatingIsland => "floating_island",
            ExtWidgetTheme::CelestialSunDial => "celestial_sun_dial",
            ExtWidgetTheme::EditorialSerif => "editorial_serif",
            ExtWidgetTheme::CyberHud => "cyber_hud",
            ExtWidgetTheme::NeonMatrix => "neon_matrix",
            _ => "horo_royal_oak",
        }
    }

    pub fn from_str(s: &str) -> Self {
        if let Some(ht) = crate::horology_config::HorologyTheme::from_str(s) {
            return Self::HOROLOGY_FOLDER[ht.idx()];
        }
        match s.trim().to_ascii_lowercase().as_str() {
            "crystal_water" | "real_water" => ExtWidgetTheme::CrystalWater,
            "rain_window" | "rainy_windowpane" => ExtWidgetTheme::RainWindowGlass,
            "zen_calm_mist" | "zen_calm" | "alpine_forest_mist" => ExtWidgetTheme::ZenCalmMist,
            "brushed_titanium" | "titanium" => ExtWidgetTheme::BrushedTitanium,
            "warm_hifi_brass" | "hifi_brass" | "walnut_brass" => ExtWidgetTheme::WarmHiFiBrass,
            "abyssal_trench" | "deep_abyssal" => ExtWidgetTheme::AbyssalTrench,
            "glacier_ice" | "nordic_ice" => ExtWidgetTheme::GlacierIce,
            "golden_hour_horizon" | "golden_hour" => ExtWidgetTheme::GoldenHourHorizon,
            "swiss_chronograph" | "horology" => ExtWidgetTheme::SwissChronograph,
            "saddle_leather" | "leather" => ExtWidgetTheme::SaddleLeather,
            "carbon_stealth" | "carbon" => ExtWidgetTheme::CarbonStealth,
            "carrara_marble" | "marble" => ExtWidgetTheme::CarraraMarble,
            "winter_snow" | "snow" => ExtWidgetTheme::WinterSnow,
            "hearth_fire" | "fire" => ExtWidgetTheme::HearthFire,
            "liquid_water" | "water" => ExtWidgetTheme::LiquidWater,
            "sakura_wind" | "sakura" => ExtWidgetTheme::SakuraWind,
            "cosmic_lens" | "cosmic" => ExtWidgetTheme::CosmicLens,
            "tesla_plasma" | "plasma" => ExtWidgetTheme::TeslaPlasma,
            "nordic_minimal" | "minimal" => ExtWidgetTheme::NordicMinimal,
            "floating_island" | "island" => ExtWidgetTheme::FloatingIsland,
            "celestial_sun_dial" | "sun_dial" | "celestial" => ExtWidgetTheme::CelestialSunDial,
            "editorial_serif" | "editorial" => ExtWidgetTheme::EditorialSerif,
            "cyber_hud" | "cyber" => ExtWidgetTheme::CyberHud,
            "neon_matrix" | "neon" => ExtWidgetTheme::NeonMatrix,
            _ => ExtWidgetTheme::AutumnCrystal,
        }
    }

    pub fn label(self) -> &'static str {
        if let Some(ht) = self.horology_theme() {
            return ht.label();
        }
        match self {
            ExtWidgetTheme::CrystalWater => "Calm Ocean Lagoon",
            ExtWidgetTheme::RainWindowGlass => "Rainy Windowpane",
            ExtWidgetTheme::ZenCalmMist => "Alpine Forest Mist",
            ExtWidgetTheme::BrushedTitanium => "Brushed Titanium Hi-Fi",
            ExtWidgetTheme::WarmHiFiBrass => "Vintage Walnut & Brass",
            ExtWidgetTheme::AbyssalTrench => "Deep Abyssal Trench",
            ExtWidgetTheme::GlacierIce => "Nordic Glacial Ice",
            ExtWidgetTheme::GoldenHourHorizon => "Golden Hour Horizon",
            ExtWidgetTheme::SwissChronograph => "Swiss Horology Steel",
            ExtWidgetTheme::SaddleLeather => "Executive Leather & Linen",
            ExtWidgetTheme::CarbonStealth => "Matte Carbon & Steel",
            ExtWidgetTheme::CarraraMarble => "Carrara Marble & Gold",
            ExtWidgetTheme::WinterSnow => "Winter Snowfall",
            ExtWidgetTheme::HearthFire => "Hearth Inferno",
            ExtWidgetTheme::LiquidWater => "Liquid Water",
            ExtWidgetTheme::SakuraWind => "Sakura Breeze",
            ExtWidgetTheme::CosmicLens => "Cosmic Gravity",
            ExtWidgetTheme::TeslaPlasma => "Tesla Plasma",
            ExtWidgetTheme::AutumnCrystal => "Autumn Crystal",
            ExtWidgetTheme::NordicMinimal => "Nordic Minimal",
            ExtWidgetTheme::FloatingIsland => "Floating Glass Pill",
            ExtWidgetTheme::CelestialSunDial => "Celestial Sun-Dial",
            ExtWidgetTheme::EditorialSerif => "Editorial Serif",
            ExtWidgetTheme::CyberHud => "Cyber HUD Deck",
            ExtWidgetTheme::NeonMatrix => "Neon Glass Matrix",
            _ => "Royal Oak Guilloché Steel",
        }
    }

    pub fn subtitle(self) -> &'static str {
        if let Some(ht) = self.horology_theme() {
            return ht.subtitle();
        }
        match self {
            ExtWidgetTheme::CrystalWater => "Voronoi water caustics • Interactive click & hover ripples",
            ExtWidgetTheme::RainWindowGlass => "Wet condensation glass • Interactive cursor wiper & droplets",
            ExtWidgetTheme::ZenCalmMist => "Volumetric pine mist • Sunbeams & drifting golden pollen",
            ExtWidgetTheme::BrushedTitanium => "Anisotropic milled titanium • Torx bolts & cursor glare",
            ExtWidgetTheme::WarmHiFiBrass => "Cathedral walnut grain • Slotted antique brass screws",
            ExtWidgetTheme::AbyssalTrench => "Bioluminescent deep trench • Swirling plankton & sonar",
            ExtWidgetTheme::GlacierIce => "Faceted glacial crystal • 45° chromatic prism refraction",
            ExtWidgetTheme::GoldenHourHorizon => "Coastal sunset glare • Cursor-parallax solar sea track",
            ExtWidgetTheme::SwissChronograph => "Engine-turned guilloché • Sapphire glass & ruby pivot",
            ExtWidgetTheme::SaddleLeather => "Pebble saddle leather • Waxed stitches & brass rivets",
            ExtWidgetTheme::CarbonStealth => "2x2 twill aerospace carbon • Stainless hex bolts & orange",
            ExtWidgetTheme::CarraraMarble => "Polished Italian Carrara marble • Glinting kintsugi gold",
            ExtWidgetTheme::WinterSnow => "Hover-reactive crystalline snowflakes & frost wake",
            ExtWidgetTheme::HearthFire => "Rising hearth flames & embers fanned by cursor hover",
            ExtWidgetTheme::LiquidWater => "Rippling water caustics radiating under your mouse",
            ExtWidgetTheme::SakuraWind => "Soft cherry blossoms & gusts swirling on hover",
            ExtWidgetTheme::CosmicLens => "Orbital starlight & warp dust bending toward cursor",
            ExtWidgetTheme::TeslaPlasma => "Electric cyan-violet arcs snapping onto cursor",
            ExtWidgetTheme::AutumnCrystal => "Warm obsidian glass • Amber gold spine & glow rim",
            ExtWidgetTheme::NordicMinimal => "Ultra-clean Swiss frost • Subtle hairline frame",
            ExtWidgetTheme::FloatingIsland => "Deep rounded capsule • Glowing inner ring & badges",
            ExtWidgetTheme::CelestialSunDial => "24h orbital sun/moon dial • Solar horizon arc & 7-day forecast",
            ExtWidgetTheme::EditorialSerif => "Classic serif headings • Script accents & warm tint",
            ExtWidgetTheme::CyberHud => "Tech corner brackets • Segmented LED bars & mono font",
            ExtWidgetTheme::NeonMatrix => "Carbon matrix backdrop • Dual-tone neon gradient rim",
            _ => "Bespoke machined horology instrument • Cast needle shadows & sapphire AR",
        }
    }

    pub fn badge(self) -> &'static str {
        if let Some(ht) = self.horology_theme() {
            return ht.badge();
        }
        match self {
            ExtWidgetTheme::CrystalWater => "Lagoon",
            ExtWidgetTheme::RainWindowGlass => "Rain",
            ExtWidgetTheme::ZenCalmMist => "Alpine",
            ExtWidgetTheme::BrushedTitanium => "CNC Ti",
            ExtWidgetTheme::WarmHiFiBrass => "Walnut",
            ExtWidgetTheme::AbyssalTrench => "Abyssal",
            ExtWidgetTheme::GlacierIce => "Glacial",
            ExtWidgetTheme::GoldenHourHorizon => "Sunset",
            ExtWidgetTheme::SwissChronograph => "Swiss",
            ExtWidgetTheme::SaddleLeather => "Leather",
            ExtWidgetTheme::CarbonStealth => "Carbon",
            ExtWidgetTheme::CarraraMarble => "Marble",
            ExtWidgetTheme::WinterSnow => "Hover FX",
            ExtWidgetTheme::HearthFire => "Hover FX",
            ExtWidgetTheme::LiquidWater => "Hover FX",
            ExtWidgetTheme::SakuraWind => "Hover FX",
            ExtWidgetTheme::CosmicLens => "Hover FX",
            ExtWidgetTheme::TeslaPlasma => "Hover FX",
            ExtWidgetTheme::AutumnCrystal => "Crystal",
            ExtWidgetTheme::NordicMinimal => "Minimal",
            ExtWidgetTheme::FloatingIsland => "Capsule",
            ExtWidgetTheme::CelestialSunDial => "Sun-Dial",
            ExtWidgetTheme::EditorialSerif => "Serif",
            ExtWidgetTheme::CyberHud => "Cyber HUD",
            ExtWidgetTheme::NeonMatrix => "Neon",
            _ => "Horology",
        }
    }

    pub fn hover_fx_preset(self) -> TaskbarVizStyle {
        match self {
            ExtWidgetTheme::CrystalWater => TaskbarVizStyle::HoverWater,
            ExtWidgetTheme::WinterSnow => TaskbarVizStyle::HoverSnow,
            ExtWidgetTheme::HearthFire => TaskbarVizStyle::HoverFire,
            ExtWidgetTheme::LiquidWater => TaskbarVizStyle::HoverWater,
            ExtWidgetTheme::SakuraWind => TaskbarVizStyle::HoverSakura,
            ExtWidgetTheme::CosmicLens => TaskbarVizStyle::HoverCosmic,
            ExtWidgetTheme::TeslaPlasma => TaskbarVizStyle::HoverPlasma,
            _ => TaskbarVizStyle::Off,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExtFontStyle {
    DefaultSans = 0,
    EditorialSerif = 1,
    CondensedBold = 2,
    CyberMono = 3,
    CalligraphyScript = 4,
    GeometricBold = 5,
}

impl ExtFontStyle {
    pub const ALL: [ExtFontStyle; 6] = [
        ExtFontStyle::DefaultSans,
        ExtFontStyle::EditorialSerif,
        ExtFontStyle::CondensedBold,
        ExtFontStyle::CyberMono,
        ExtFontStyle::CalligraphyScript,
        ExtFontStyle::GeometricBold,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ExtFontStyle::DefaultSans => "SF Pro",
            ExtFontStyle::EditorialSerif => "Editorial",
            ExtFontStyle::CondensedBold => "Morganite",
            ExtFontStyle::CyberMono => "Consolas",
            ExtFontStyle::CalligraphyScript => "Tuesday",
            ExtFontStyle::GeometricBold => "Metropolis",
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => ExtFontStyle::EditorialSerif,
            2 => ExtFontStyle::CondensedBold,
            3 => ExtFontStyle::CyberMono,
            4 => ExtFontStyle::CalligraphyScript,
            5 => ExtFontStyle::GeometricBold,
            _ => ExtFontStyle::DefaultSans,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExtSubTab {
    Layout,
    Features,
    Appearance,
    Materials,
    NotesText,
    WorldClockCities,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WorldClockCity {
    pub name: &'static str,
    pub offset_mins: i32,
    pub tz_abbr: &'static str,
}

/// Curated 48-city global timezone database for user-selectable World Clock slots.
pub const WORLD_CLOCK_CITIES: [WorldClockCity; 48] = [
    // Core Global Hubs (Page 1: 0..12)
    WorldClockCity { name: "New York", offset_mins: -300, tz_abbr: "EST" },
    WorldClockCity { name: "London", offset_mins: 0, tz_abbr: "GMT" },
    WorldClockCity { name: "Mumbai", offset_mins: 330, tz_abbr: "IST" },
    WorldClockCity { name: "Tokyo", offset_mins: 540, tz_abbr: "JST" },
    WorldClockCity { name: "San Francisco", offset_mins: -480, tz_abbr: "PST" },
    WorldClockCity { name: "Dubai", offset_mins: 240, tz_abbr: "GST" },
    WorldClockCity { name: "Singapore", offset_mins: 480, tz_abbr: "SGT" },
    WorldClockCity { name: "Sydney", offset_mins: 660, tz_abbr: "AEDT" },
    WorldClockCity { name: "UTC", offset_mins: 0, tz_abbr: "UTC" },
    WorldClockCity { name: "Paris", offset_mins: 60, tz_abbr: "CET" },
    WorldClockCity { name: "Berlin", offset_mins: 60, tz_abbr: "CET" },
    WorldClockCity { name: "Toronto", offset_mins: -300, tz_abbr: "EST" },
    // Americas (Page 2: 12..24)
    WorldClockCity { name: "Los Angeles", offset_mins: -480, tz_abbr: "PST" },
    WorldClockCity { name: "Seattle", offset_mins: -480, tz_abbr: "PST" },
    WorldClockCity { name: "Chicago", offset_mins: -360, tz_abbr: "CST" },
    WorldClockCity { name: "Denver", offset_mins: -420, tz_abbr: "MST" },
    WorldClockCity { name: "Miami", offset_mins: -300, tz_abbr: "EST" },
    WorldClockCity { name: "Vancouver", offset_mins: -480, tz_abbr: "PST" },
    WorldClockCity { name: "Mexico City", offset_mins: -360, tz_abbr: "CST" },
    WorldClockCity { name: "Sao Paulo", offset_mins: -180, tz_abbr: "BRT" },
    WorldClockCity { name: "Buenos Aires", offset_mins: -180, tz_abbr: "ART" },
    WorldClockCity { name: "Bogota", offset_mins: -300, tz_abbr: "COT" },
    WorldClockCity { name: "Honolulu", offset_mins: -600, tz_abbr: "HST" },
    WorldClockCity { name: "Anchorage", offset_mins: -540, tz_abbr: "AKST" },
    // Europe & Africa (Page 3: 24..36)
    WorldClockCity { name: "Amsterdam", offset_mins: 60, tz_abbr: "CET" },
    WorldClockCity { name: "Madrid", offset_mins: 60, tz_abbr: "CET" },
    WorldClockCity { name: "Rome", offset_mins: 60, tz_abbr: "CET" },
    WorldClockCity { name: "Zurich", offset_mins: 60, tz_abbr: "CET" },
    WorldClockCity { name: "Stockholm", offset_mins: 60, tz_abbr: "CET" },
    WorldClockCity { name: "Dublin", offset_mins: 0, tz_abbr: "GMT" },
    WorldClockCity { name: "Lisbon", offset_mins: 0, tz_abbr: "WET" },
    WorldClockCity { name: "Athens", offset_mins: 120, tz_abbr: "EET" },
    WorldClockCity { name: "Istanbul", offset_mins: 180, tz_abbr: "TRT" },
    WorldClockCity { name: "Cairo", offset_mins: 120, tz_abbr: "EET" },
    WorldClockCity { name: "Johannesburg", offset_mins: 120, tz_abbr: "SAST" },
    WorldClockCity { name: "Nairobi", offset_mins: 180, tz_abbr: "EAT" },
    // Asia & Pacific (Page 4: 36..48)
    WorldClockCity { name: "New Delhi", offset_mins: 330, tz_abbr: "IST" },
    WorldClockCity { name: "Bengaluru", offset_mins: 330, tz_abbr: "IST" },
    WorldClockCity { name: "Kathmandu", offset_mins: 345, tz_abbr: "NPT" },
    WorldClockCity { name: "Dhaka", offset_mins: 360, tz_abbr: "BST" },
    WorldClockCity { name: "Riyadh", offset_mins: 180, tz_abbr: "AST" },
    WorldClockCity { name: "Bangkok", offset_mins: 420, tz_abbr: "ICT" },
    WorldClockCity { name: "Hong Kong", offset_mins: 480, tz_abbr: "HKT" },
    WorldClockCity { name: "Shanghai", offset_mins: 480, tz_abbr: "CST" },
    WorldClockCity { name: "Taipei", offset_mins: 480, tz_abbr: "CST" },
    WorldClockCity { name: "Seoul", offset_mins: 540, tz_abbr: "KST" },
    WorldClockCity { name: "Melbourne", offset_mins: 660, tz_abbr: "AEDT" },
    WorldClockCity { name: "Auckland", offset_mins: 780, tz_abbr: "NZDT" },
];

pub fn default_world_clock_cities() -> [String; 4] {
    [
        "New York".to_string(),
        "London".to_string(),
        "Tokyo".to_string(),
        "Sydney".to_string(),
    ]
}

pub fn world_clock_preset_cities(mode_idx: u8) -> [&'static str; 4] {
    match mode_idx {
        1 => ["San Francisco", "Berlin", "Dubai", "Singapore"],
        2 => ["UTC", "New York", "Mumbai", "Tokyo"],
        3 => ["London", "Paris", "Mumbai", "Kathmandu"],
        _ => ["New York", "London", "Tokyo", "Sydney"],
    }
}

pub fn resolve_world_clock_city(name: &str) -> WorldClockCity {
    let key = name.trim();
    if let Some(&c) = WORLD_CLOCK_CITIES
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(key))
    {
        return c;
    }
    WORLD_CLOCK_CITIES[8] // UTC fallback
}

pub fn resolve_world_clock_slots(cfg: &AppConfig) -> [WorldClockCity; 4] {
    [
        resolve_world_clock_city(&cfg.world_clock_cities[0]),
        resolve_world_clock_city(&cfg.world_clock_cities[1]),
        resolve_world_clock_city(&cfg.world_clock_cities[2]),
        resolve_world_clock_city(&cfg.world_clock_cities[3]),
    ]
}

pub fn format_utc_offset(offset_mins: i32) -> String {
    let sign = if offset_mins >= 0 { '+' } else { '-' };
    let abs = offset_mins.abs();
    let h = abs / 60;
    let m = abs % 60;
    if m == 0 {
        format!("UTC{}{}", sign, h)
    } else {
        format!("UTC{}{}:{:02}", sign, h, m)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ExtWidgetConfig {
    pub enabled: bool,
    pub x: i32,
    pub y: i32,
    pub theme: ExtWidgetTheme,

    // Sub-tab 1: Layout & Geometry
    pub scale_pct: u8,       // 50..=180
    pub width_pct: u8,       // 70..=150
    pub corner_radius: u8,   // 0..=36
    pub padding: u8,         // 4..=28
    pub align: ClockAlign,
    pub show_header: bool,
    pub show_primary: bool,
    pub show_icon: bool,
    pub show_dividers: bool,
    pub show_footer: bool,
    pub compact_mode: bool,

    // Sub-tab 2: Widget-Specific Content & Features
    pub mode_idx: u8,        // 0..=3
    pub param1_pct: u8,      // 0..=100
    pub param2_pct: u8,      // 0..=100
    pub feats: [bool; 6],

    // Sub-tab 3: Glass, Colors & Typography
    pub show_plate: bool,
    pub glass_alpha: u8,     // 0..=180
    pub rim_alpha: u8,       // 0..=255
    pub rim_width_tenths: u8,// 5..=30 (0.5px .. 3.0px)
    pub show_shadow: bool,
    pub match_wallpaper: bool,
    pub use_custom_color: bool,
    pub accent_rgb: u32,
    pub text_rgb: u32,
    pub bg_rgb: u32,
    pub font_style: ExtFontStyle,
    pub custom_font: String,
    pub font_scale_pct: u8,  // 75..=135
    pub hover_fx: TaskbarVizStyle,
    pub elem_transforms: [ClockElemTransform; 6],
    pub elem_fonts: [String; 6],
    pub horology: crate::horology_config::HorologyPartConfig,
}

impl ExtWidgetConfig {
    pub fn default_for(id: ExtWidgetId) -> Self {
        let (x, y) = id.default_pos();
        Self {
            enabled: false,
            x,
            y,
            theme: ExtWidgetTheme::AutumnCrystal,
            scale_pct: 100,
            width_pct: 100,
            corner_radius: 18,
            padding: 14,
            align: ClockAlign::Left,
            show_header: true,
            show_primary: true,
            show_icon: true,
            show_dividers: true,
            show_footer: true,
            compact_mode: false,
            mode_idx: 0,
            param1_pct: 65,
            param2_pct: 60,
            feats: [true, true, true, true, false, true],
            show_plate: true,
            glass_alpha: 62,
            rim_alpha: 135,
            rim_width_tenths: 12,
            show_shadow: true,
            match_wallpaper: false,
            use_custom_color: false,
            accent_rgb: 0xF5A642,
            text_rgb: 0xFFF3DC,
            bg_rgb: 0x16100C,
            font_style: ExtFontStyle::DefaultSans,
            custom_font: String::new(),
            font_scale_pct: 100,
            hover_fx: TaskbarVizStyle::Off,
            elem_transforms: [ClockElemTransform::default(); 6],
            elem_fonts: std::array::from_fn(|_| String::new()),
            horology: crate::horology_config::HorologyPartConfig::default(),
        }
    }

    #[inline]
    pub fn is_slot_visible(&self, slot_idx: usize) -> bool {
        let flag = match slot_idx {
            0 => self.show_header,
            1 => self.show_primary,
            2 => self.show_footer,
            3 => self.show_icon,
            4 => self.show_dividers,
            5 => self.show_plate,
            _ => true,
        };
        flag && self
            .elem_transforms
            .get(slot_idx)
            .map(|tr| tr.visible)
            .unwrap_or(true)
    }

    #[inline]
    pub fn is_all_elements_off(&self) -> bool {
        !(0..6).any(|i| self.is_slot_visible(i))
    }

    pub fn apply_theme_preset(&mut self, theme: ExtWidgetTheme) {
        self.theme = theme;
        self.match_wallpaper = false;
        self.hover_fx = theme.hover_fx_preset();
        self.custom_font.clear();
        self.show_header = true;
        self.show_primary = true;
        self.show_icon = true;
        self.show_footer = true;
        self.elem_transforms = [ClockElemTransform::default(); 6];
        self.elem_fonts = std::array::from_fn(|_| String::new());
        match theme {
            ExtWidgetTheme::WinterSnow => {
                self.show_plate = true;
                self.glass_alpha = 68;
                self.rim_alpha = 165;
                self.rim_width_tenths = 12;
                self.corner_radius = 18;
                self.font_style = ExtFontStyle::DefaultSans;
                self.use_custom_color = true;
                self.accent_rgb = 0x78D4FF;
                self.text_rgb = 0xF2FAFF;
                self.bg_rgb = 0x0E1826;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::HearthFire => {
                self.show_plate = true;
                self.glass_alpha = 74;
                self.rim_alpha = 180;
                self.rim_width_tenths = 13;
                self.corner_radius = 16;
                self.font_style = ExtFontStyle::GeometricBold;
                self.use_custom_color = true;
                self.accent_rgb = 0xFF7622;
                self.text_rgb = 0xFFF2E0;
                self.bg_rgb = 0x1A0C0A;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::LiquidWater => {
                self.show_plate = true;
                self.glass_alpha = 62;
                self.rim_alpha = 170;
                self.rim_width_tenths = 12;
                self.corner_radius = 22;
                self.font_style = ExtFontStyle::DefaultSans;
                self.use_custom_color = true;
                self.accent_rgb = 0x2EDEF0;
                self.text_rgb = 0xE8FCFF;
                self.bg_rgb = 0x081822;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::SakuraWind => {
                self.show_plate = true;
                self.glass_alpha = 68;
                self.rim_alpha = 165;
                self.rim_width_tenths = 12;
                self.corner_radius = 20;
                self.font_style = ExtFontStyle::EditorialSerif;
                self.use_custom_color = true;
                self.accent_rgb = 0xFF8AB4;
                self.text_rgb = 0xFFF2F8;
                self.bg_rgb = 0x1A0E16;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::CosmicLens => {
                self.show_plate = true;
                self.glass_alpha = 76;
                self.rim_alpha = 180;
                self.rim_width_tenths = 13;
                self.corner_radius = 18;
                self.font_style = ExtFontStyle::GeometricBold;
                self.use_custom_color = true;
                self.accent_rgb = 0x987EFF;
                self.text_rgb = 0xF2F4FF;
                self.bg_rgb = 0x0E0C1C;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::TeslaPlasma => {
                self.show_plate = true;
                self.glass_alpha = 80;
                self.rim_alpha = 205;
                self.rim_width_tenths = 14;
                self.corner_radius = 14;
                self.font_style = ExtFontStyle::CyberMono;
                self.use_custom_color = true;
                self.accent_rgb = 0x40F0FF;
                self.text_rgb = 0xF0FAFF;
                self.bg_rgb = 0x100A1E;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::AutumnCrystal => {
                self.show_plate = true;
                self.glass_alpha = 62;
                self.rim_alpha = 135;
                self.rim_width_tenths = 12;
                self.corner_radius = 18;
                self.font_style = ExtFontStyle::DefaultSans;
                self.use_custom_color = true;
                self.accent_rgb = 0xEE864A;
                self.text_rgb = 0xFFF6EC;
                self.bg_rgb = 0x1A100E;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::NordicMinimal => {
                self.show_plate = true;
                self.glass_alpha = 28;
                self.rim_alpha = 60;
                self.rim_width_tenths = 8;
                self.corner_radius = 12;
                self.font_style = ExtFontStyle::DefaultSans;
                self.use_custom_color = true;
                self.accent_rgb = 0xC6D8EC;
                self.text_rgb = 0xFFFFFF;
                self.bg_rgb = 0x14171C;
                self.show_shadow = false;
                self.show_dividers = false;
            }
            ExtWidgetTheme::FloatingIsland => {
                self.show_plate = true;
                self.glass_alpha = 92;
                self.rim_alpha = 175;
                self.rim_width_tenths = 14;
                self.corner_radius = 28;
                self.font_style = ExtFontStyle::GeometricBold;
                self.use_custom_color = true;
                self.accent_rgb = 0x4CC4FF;
                self.text_rgb = 0xF6FCFF;
                self.bg_rgb = 0x0E1218;
                self.show_shadow = true;
                self.show_dividers = false;
            }
            ExtWidgetTheme::CelestialSunDial => {
                self.show_plate = true;
                self.glass_alpha = 138;
                self.rim_alpha = 158;
                self.rim_width_tenths = 12;
                self.corner_radius = 22;
                self.font_style = ExtFontStyle::DefaultSans;
                self.use_custom_color = true;
                self.accent_rgb = 0xFF765C;
                self.text_rgb = 0xF8FAFC;
                self.bg_rgb = 0x181020;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::EditorialSerif => {
                self.show_plate = true;
                self.glass_alpha = 56;
                self.rim_alpha = 115;
                self.rim_width_tenths = 10;
                self.corner_radius = 14;
                self.font_style = ExtFontStyle::EditorialSerif;
                self.use_custom_color = true;
                self.accent_rgb = 0xEE9EA8;
                self.text_rgb = 0xFEF5F6;
                self.bg_rgb = 0x1E0E12;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::CyberHud => {
                self.show_plate = true;
                self.glass_alpha = 80;
                self.rim_alpha = 215;
                self.rim_width_tenths = 15;
                self.corner_radius = 4;
                self.font_style = ExtFontStyle::CyberMono;
                self.use_custom_color = true;
                self.accent_rgb = 0x5CE1E6;
                self.text_rgb = 0xE6FFFF;
                self.bg_rgb = 0x0A1017;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::NeonMatrix => {
                self.show_plate = true;
                self.glass_alpha = 86;
                self.rim_alpha = 230;
                self.rim_width_tenths = 16;
                self.corner_radius = 16;
                self.font_style = ExtFontStyle::CondensedBold;
                self.use_custom_color = true;
                self.accent_rgb = 0xFF6B8B;
                self.text_rgb = 0xFFF0F5;
                self.bg_rgb = 0x110B18;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::CrystalWater => {
                self.show_plate = true;
                self.glass_alpha = 188;
                self.rim_alpha = 215;
                self.rim_width_tenths = 15;
                self.corner_radius = 22;
                self.font_style = ExtFontStyle::DefaultSans;
                self.use_custom_color = true;
                self.accent_rgb = 0x5CEEFF;
                self.text_rgb = 0xF2FEFF;
                self.bg_rgb = 0x0C6694;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::ZenCalmMist => {
                self.show_plate = true;
                self.glass_alpha = 205;
                self.rim_alpha = 155;
                self.rim_width_tenths = 11;
                self.corner_radius = 20;
                self.font_style = ExtFontStyle::EditorialSerif;
                self.use_custom_color = true;
                self.accent_rgb = 0xA6D2BE;
                self.text_rgb = 0xF2F8F4;
                self.bg_rgb = 0x243432;
                self.show_shadow = false;
                self.show_dividers = true;
            }
            ExtWidgetTheme::BrushedTitanium => {
                self.show_plate = true;
                self.glass_alpha = 236;
                self.rim_alpha = 205;
                self.rim_width_tenths = 14;
                self.corner_radius = 10;
                self.font_style = ExtFontStyle::GeometricBold;
                self.use_custom_color = true;
                self.accent_rgb = 0xFFA726;
                self.text_rgb = 0xF4F7FA;
                self.bg_rgb = 0x1C1E22;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::WarmHiFiBrass => {
                self.show_plate = true;
                self.glass_alpha = 238;
                self.rim_alpha = 210;
                self.rim_width_tenths = 15;
                self.corner_radius = 12;
                self.font_style = ExtFontStyle::EditorialSerif;
                self.use_custom_color = true;
                self.accent_rgb = 0xD4AF37;
                self.text_rgb = 0xFFF2DC;
                self.bg_rgb = 0x231709;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::SwissChronograph => {
                self.show_plate = true;
                self.glass_alpha = 238;
                self.rim_alpha = 215;
                self.rim_width_tenths = 15;
                self.corner_radius = 16;
                self.font_style = ExtFontStyle::EditorialSerif;
                self.use_custom_color = true;
                self.accent_rgb = 0x70AEFF;
                self.text_rgb = 0xF4F8FF;
                self.bg_rgb = 0x0F1C34;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::SaddleLeather => {
                self.show_plate = true;
                self.glass_alpha = 242;
                self.rim_alpha = 195;
                self.rim_width_tenths = 14;
                self.corner_radius = 14;
                self.font_style = ExtFontStyle::EditorialSerif;
                self.use_custom_color = true;
                self.accent_rgb = 0xE2AE5C;
                self.text_rgb = 0xFCF4E6;
                self.bg_rgb = 0x542E18;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::CarbonStealth => {
                self.show_plate = true;
                self.glass_alpha = 242;
                self.rim_alpha = 185;
                self.rim_width_tenths = 13;
                self.corner_radius = 10;
                self.font_style = ExtFontStyle::CyberMono;
                self.use_custom_color = true;
                self.accent_rgb = 0xFF6B35;
                self.text_rgb = 0xEDF2F4;
                self.bg_rgb = 0x121212;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::CarraraMarble => {
                self.show_plate = true;
                self.glass_alpha = 242;
                self.rim_alpha = 210;
                self.rim_width_tenths = 14;
                self.corner_radius = 14;
                self.font_style = ExtFontStyle::EditorialSerif;
                self.use_custom_color = true;
                self.accent_rgb = 0xD4AF37;
                self.text_rgb = 0x222226;
                self.bg_rgb = 0xEFECE6;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::RainWindowGlass => {
                self.show_plate = true;
                self.glass_alpha = 204;
                self.rim_alpha = 185;
                self.rim_width_tenths = 13;
                self.corner_radius = 20;
                self.font_style = ExtFontStyle::DefaultSans;
                self.use_custom_color = true;
                self.accent_rgb = 0x8A9EA7;
                self.text_rgb = 0xE6ECEF;
                self.bg_rgb = 0x1A1D20;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::AbyssalTrench => {
                self.show_plate = true;
                self.glass_alpha = 232;
                self.rim_alpha = 215;
                self.rim_width_tenths = 14;
                self.corner_radius = 20;
                self.font_style = ExtFontStyle::DefaultSans;
                self.use_custom_color = true;
                self.accent_rgb = 0x00FFCC;
                self.text_rgb = 0xE0FFF8;
                self.bg_rgb = 0x020B14;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::GlacierIce => {
                self.show_plate = true;
                self.glass_alpha = 216;
                self.rim_alpha = 220;
                self.rim_width_tenths = 15;
                self.corner_radius = 12;
                self.font_style = ExtFontStyle::DefaultSans;
                self.use_custom_color = true;
                self.accent_rgb = 0xA0E7E5;
                self.text_rgb = 0xE0F4FF;
                self.bg_rgb = 0x0B192C;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            ExtWidgetTheme::GoldenHourHorizon => {
                self.show_plate = true;
                self.glass_alpha = 224;
                self.rim_alpha = 215;
                self.rim_width_tenths = 14;
                self.corner_radius = 20;
                self.font_style = ExtFontStyle::EditorialSerif;
                self.use_custom_color = true;
                self.accent_rgb = 0xFFD166;
                self.text_rgb = 0xFFE3D8;
                self.bg_rgb = 0x2B0938;
                self.show_shadow = true;
                self.show_dividers = true;
            }
            t if t.horology_theme().is_some() => {
                let ht = t.horology_theme().unwrap();
                let (_bez, dial, hands, lume, _jewel) = ht.default_colors();
                self.show_plate = true;
                self.glass_alpha = 175;
                self.rim_alpha = 215;
                self.rim_width_tenths = 14;
                self.corner_radius = 16;
                self.font_style = if ht.is_light_dial()
                    || matches!(
                        ht,
                        crate::horology_config::HorologyTheme::PatekMoonphase
                            | crate::horology_config::HorologyTheme::TourbillonGold
                            | crate::horology_config::HorologyTheme::WalnutRegulator
                    ) {
                    ExtFontStyle::EditorialSerif
                } else {
                    ExtFontStyle::GeometricBold
                };
                self.use_custom_color = false;
                self.accent_rgb = lume;
                self.text_rgb = hands;
                self.bg_rgb = dial;
                self.show_shadow = true;
                self.show_dividers = true;
                self.horology = crate::horology_config::HorologyPartConfig::default();
            }
            _ => {}
        }
    }

    pub fn logical_size(&self, id: ExtWidgetId) -> (f32, f32) {
        let (bw, bh) = if id == ExtWidgetId::Weather
            && (self.theme == ExtWidgetTheme::CelestialSunDial
                || self.theme.horology_theme().is_some())
        {
            if self.compact_mode {
                (336.0, 178.0)
            } else {
                (372.0, 214.0)
            }
        } else {
            id.base_size(self.compact_mode)
        };
        let w = bw * (self.width_pct as f32 / 100.0);
        (w, bh)
    }

    pub fn to_csv(&self) -> String {
        let b = |v: bool| if v { 1 } else { 0 };
        let cf_clean = self.custom_font.replace([',', '\r', '\n'], "");
        format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},0x{:06X},0x{:06X},0x{:06X},{},{},{},{}",
            b(self.enabled),
            self.x,
            self.y,
            self.theme.as_str(),
            self.scale_pct,
            self.width_pct,
            self.corner_radius,
            self.padding,
            self.align.as_str(),
            b(self.show_header),
            b(self.show_icon),
            b(self.show_dividers),
            b(self.show_footer),
            b(self.compact_mode),
            self.mode_idx,
            self.param1_pct,
            self.param2_pct,
            (0..6).fold(0u8, |acc, i| acc | (if self.feats[i] { 1 << i } else { 0 })),
            b(self.show_plate),
            self.glass_alpha,
            self.rim_alpha,
            self.rim_width_tenths,
            b(self.show_shadow),
            b(self.match_wallpaper),
            b(self.use_custom_color),
            self.font_style as u8,
            self.accent_rgb & 0x00FF_FFFF,
            self.text_rgb & 0x00FF_FFFF,
            self.bg_rgb & 0x00FF_FFFF,
            self.font_scale_pct,
            b(self.show_primary),
            self.hover_fx.as_str(),
            cf_clean
        )
    }

    pub fn from_csv(id: ExtWidgetId, s: &str) -> Self {
        let mut c = Self::default_for(id);
        let p: Vec<&str> = s.split(',').collect();
        if p.len() < 30 {
            return c;
        }
        let pb = |idx: usize| p.get(idx).map(|v| v.trim() == "1").unwrap_or(false);
        let pu8 = |idx: usize, def: u8| p.get(idx).and_then(|v| v.trim().parse::<u8>().ok()).unwrap_or(def);
        let pi32 = |idx: usize, def: i32| p.get(idx).and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(def);
        let phex = |idx: usize, def: u32| {
            p.get(idx)
                .and_then(|v| {
                    let t = v.trim().trim_start_matches("0x").trim_start_matches("0X");
                    u32::from_str_radix(t, 16).ok()
                })
                .unwrap_or(def)
        };
        c.enabled = pb(0);
        c.x = pi32(1, c.x).clamp(-100, 2400);
        c.y = pi32(2, c.y).clamp(-50, 1600);
        c.theme = ExtWidgetTheme::from_str(p.get(3).copied().unwrap_or(""));
        c.scale_pct = pu8(4, 100).clamp(50, 180);
        c.width_pct = pu8(5, 100).clamp(70, 150);
        c.corner_radius = pu8(6, 18).min(36);
        c.padding = pu8(7, 14).clamp(4, 28);
        c.align = ClockAlign::from_str(p.get(8).copied().unwrap_or("left"));
        c.show_header = pb(9);
        c.show_icon = pb(10);
        c.show_dividers = pb(11);
        c.show_footer = pb(12);
        c.compact_mode = pb(13);
        c.mode_idx = pu8(14, 0).min(if id == ExtWidgetId::SearchBar { 9 } else { 3 });
        c.param1_pct = pu8(15, 65).min(100);
        c.param2_pct = pu8(16, 60).min(100);
        let mask = pu8(17, 0b101111);
        for i in 0..6 {
            c.feats[i] = (mask & (1 << i)) != 0;
        }
        c.show_plate = pb(18);
        c.glass_alpha = pu8(19, 62).min(180);
        c.rim_alpha = pu8(20, 135);
        c.rim_width_tenths = pu8(21, 12).clamp(5, 30);
        c.show_shadow = pb(22);
        c.match_wallpaper = pb(23);
        c.use_custom_color = pb(24);
        c.font_style = ExtFontStyle::from_u8(pu8(25, 0));
        c.accent_rgb = phex(26, 0xF5A642);
        c.text_rgb = phex(27, 0xFFF3DC);
        c.bg_rgb = phex(28, 0x16100C);
        c.font_scale_pct = pu8(29, 100).clamp(75, 135);
        c.show_primary = p.get(30).map(|v| v.trim() != "0").unwrap_or(true);
        c.hover_fx = p
            .get(31)
            .copied()
            .map(TaskbarVizStyle::from_str)
            .unwrap_or_else(|| c.theme.hover_fx_preset());
        c.custom_font = p.get(32).map(|v| v.trim().to_string()).unwrap_or_default();
        c
    }
}

pub fn default_ext_widgets() -> [ExtWidgetConfig; EXT_WIDGET_COUNT] {
    std::array::from_fn(|i| ExtWidgetConfig::default_for(ExtWidgetId::ALL[i]))
}

pub fn default_notes_items() -> Vec<(bool, String)> {
    vec![
        (true, "Polish AutumnDeck live themes".to_string()),
        (false, "Review daily workspace layout".to_string()),
        (false, " customize desktop widgets".trim().to_string()),
        (false, "Focus session - 25m sprint".to_string()),
    ]
}

pub const SEARCH_ENGINES: [(&str, &str, &str); 10] = [
    ("Google", "https://www.google.com", "https://www.google.com/search?q={q}"),
    ("Bing", "https://www.bing.com", "https://www.bing.com/search?q={q}"),
    ("DuckDuckGo", "https://duckduckgo.com", "https://duckduckgo.com/?q={q}"),
    ("Brave", "https://search.brave.com", "https://search.brave.com/search?q={q}"),
    ("Yahoo", "https://search.yahoo.com", "https://search.yahoo.com/search?p={q}"),
    ("YouTube", "https://www.youtube.com", "https://www.youtube.com/results?search_query={q}"),
    ("Perplexity", "https://www.perplexity.ai", "https://www.perplexity.ai/search?q={q}"),
    ("Wikipedia", "https://en.wikipedia.org", "https://en.wikipedia.org/wiki/Special:Search?search={q}"),
    ("GitHub", "https://github.com", "https://github.com/search?q={q}"),
    ("Startpage", "https://www.startpage.com", "https://www.startpage.com/do/search?q={q}"),
];

pub fn search_engine_name(mode_idx: u8) -> &'static str {
    let idx = (mode_idx as usize).min(SEARCH_ENGINES.len() - 1);
    SEARCH_ENGINES[idx].0
}

pub fn encode_search_query(q: &str) -> String {
    let mut out = String::with_capacity(q.len() * 2);
    for b in q.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push('+'),
            other => {
                out.push('%');
                let hi = (other >> 4) & 0x0F;
                let lo = other & 0x0F;
                out.push(char::from_digit(hi as u32, 16).unwrap_or('0').to_ascii_uppercase());
                out.push(char::from_digit(lo as u32, 16).unwrap_or('0').to_ascii_uppercase());
            }
        }
    }
    out
}

pub struct ExtWidgetFeatureSpec {
    pub mode_title: &'static str,
    pub modes: [&'static str; 4],
    pub param1_label: &'static str,
    pub param2_label: &'static str,
    pub feat_labels: [&'static str; 6],
}

pub fn widget_feature_spec(id: ExtWidgetId) -> ExtWidgetFeatureSpec {
    match id {
        ExtWidgetId::Weather => ExtWidgetFeatureSpec {
            mode_title: "Location",
            modes: ["Auto Local", "New York", "London", "Tokyo"],
            param1_label: "Forecast Columns",
            param2_label: "Icon Glow Intensity",
            feat_labels: [
                "Use Fahrenheit (°F)",
                "Show 7-Day Forecast Strip",
                "Show Humidity & Wind Speed",
                "Show High / Low Temp Range",
                "Show Feels-Like & UV Badge",
                "Animated Weather Particles",
            ],
        },
        ExtWidgetId::SearchBar => ExtWidgetFeatureSpec {
            mode_title: "Engine",
            modes: ["Google", "Bing", "DuckDuckGo", "Brave"],
            param1_label: "Input Bar Height",
            param2_label: "Focus Ring Glow",
            feat_labels: [
                "Show Search Engine Pill",
                "Show Keyboard Shortcut Hint",
                "Show Quick Engine Switcher",
                "Show Search Arrow Button",
                "Auto-Clear Query After Launch",
                "Show Live Blinking Caret",
            ],
        },
        ExtWidgetId::Greeting => ExtWidgetFeatureSpec {
            mode_title: "Quote Topic",
            modes: ["Stoic & Wisdom", "Builders & Tech", "Zen & Nature", "Literature"],
            param1_label: "Greeting Size",
            param2_label: "Quote Contrast",
            feat_labels: [
                "Show Personalized Greeting",
                "Show Day-Phase Sun / Moon Orb",
                "Show Daily Inspiration Quote",
                "Show Quote Author Attribution",
                "Show Next-Quote Refresh Button",
                "Use Italic Calligraphy Quote",
            ],
        },
        ExtWidgetId::Network => ExtWidgetFeatureSpec {
            mode_title: "Speed Unit",
            modes: ["Auto MB/s", "Megabits (Mbps)", "KB/s Fixed", "Compact Dual"],
            param1_label: "Graph History Density",
            param2_label: "Peak Scale Ceiling",
            feat_labels: [
                "Show 60s Live Sparkline Graph",
                "Show Upload & Download Arrows",
                "Show Ping / Latency Badge (ms)",
                "Show Local IPv4 Address",
                "Highlight Peak Traffic Spikes",
                "Fill Area Under Sparkline",
            ],
        },
        ExtWidgetId::Gpu => ExtWidgetFeatureSpec {
            mode_title: "Primary Focus",
            modes: ["Core Load %", "VRAM Memory", "Core Temp °C", "Clock MHz"],
            param1_label: "Telemetry Bar Height",
            param2_label: "Thermal Warning Level",
            feat_labels: [
                "Show Dedicated VRAM Usage GB",
                "Show GPU Temperature (°C)",
                "Show GPU Core Clock (MHz)",
                "Show Live Load Sparkline",
                "Show Adapter Model Badge",
                "Glow Coral Above Warning Temp",
            ],
        },
        ExtWidgetId::AudioSwitcher => ExtWidgetFeatureSpec {
            mode_title: "Panel Mode",
            modes: ["All Outputs", "Speakers + Buds", "Studio Mixer", "Compact Pill"],
            param1_label: "Volume Step Size",
            param2_label: "Meter Sensitivity",
            feat_labels: [
                "Show Quick Output Device Pills",
                "Show Master Volume Bar & %",
                "Show Quick - / Mute / + Buttons",
                "Show Live Audio Level Meter",
                "Show 24-Bit Studio Format Badge",
                "One-Click Sound Control Panel",
            ],
        },
        ExtWidgetId::Notes => ExtWidgetFeatureSpec {
            mode_title: "Note Style",
            modes: ["To-Do Checklist", "Scratchpad", "Priority List", "Numbered Steps"],
            param1_label: "Line Spacing",
            param2_label: "Checkmark Glow",
            feat_labels: [
                "Interactive Desktop Checkboxes",
                "Strike-Through Completed Items",
                "Show Completed Progress Counter",
                "Show + Add & Clear Done Buttons",
                "Show Bullet / Priority Badges",
                "Allow Direct Desktop Typing",
            ],
        },
        ExtWidgetId::Calendar => ExtWidgetFeatureSpec {
            mode_title: "Week Start",
            modes: ["Monday First", "Sunday First", "Agenda Split", "Compact Grid"],
            param1_label: "Cell Spacing",
            param2_label: "Today Ring Glow",
            feat_labels: [
                "Highlight Today in Sun-Gold Ring",
                "Tint Weekend Columns",
                "Show Prev / Today / Next Buttons",
                "Show Upcoming Agenda Line Below",
                "Show Day-of-Year & Week Number",
                "Show Event Indicator Dots",
            ],
        },
        ExtWidgetId::Pomodoro => ExtWidgetFeatureSpec {
            mode_title: "Timer Preset",
            modes: ["25m / 5m Classic", "50m / 10m Deep", "15m / 3m Sprint", "45m / 15m Study"],
            param1_label: "Progress Ring Width",
            param2_label: "Pulse Glow Intensity",
            feat_labels: [
                "Show Circular Progress Arc",
                "Show Session Streak Dots",
                "Show Play / Pause / Reset Controls",
                "Show Skip Phase Button",
                "Auto-Roll Into Break Phase",
                "Show Phase Status Badge",
            ],
        },
        ExtWidgetId::WorldClock => ExtWidgetFeatureSpec {
            mode_title: "City Pack",
            modes: [
                "NY • LON • TYO • SYD",
                "SF • BER • DXB • SIN",
                "UTC • EST • IST • JST",
                "LON • PAR • MUM • KTM",
            ],
            param1_label: "City Row Spacing",
            param2_label: "Clock Dial Size",
            feat_labels: [
                "Use 24-Hour World Format",
                "Show UTC Offset Badges",
                "Show Mini Analog Clock Dials",
                "Show Day Offset (Today / +1d)",
                "Show Day / Night Sun-Moon Icon",
                "Show 4 Cities (Off = 3 Cities)",
            ],
        },
        ExtWidgetId::Clipboard => ExtWidgetFeatureSpec {
            mode_title: "History Depth",
            modes: ["4 Snippets", "3 Snippets", "2 Compact", "Detailed List"],
            param1_label: "Row Height",
            param2_label: "Copy Flash Duration",
            feat_labels: [
                "Live Monitor Windows Clipboard",
                "One-Click Re-Copy on Desktop",
                "Show Character Length Badge",
                "Show Clear History Button",
                "Mask Long Tokens / Passwords",
                "Pin Top Slot Against Overwrite",
            ],
        },
        ExtWidgetId::Drives => ExtWidgetFeatureSpec {
            mode_title: "Gauge Style",
            modes: ["Radial Rings", "Segmented Bars", "Minimal Capsules", "Capacity Table"],
            param1_label: "Ring / Bar Thickness",
            param2_label: "Low-Space Alert %",
            feat_labels: [
                "Show Free GB & Total Capacity",
                "Show Used Percentage Readout",
                "Click Drive to Open Explorer",
                "Show Read / Write Activity LED",
                "Scan All Fixed & USB Drives",
                "Warn in Coral When >85% Full",
            ],
        },
        ExtWidgetId::Processes => ExtWidgetFeatureSpec {
            mode_title: "Sort Order",
            modes: ["By RAM (MB)", "By CPU Load", "Top 3 Compact", "Top 4 Detailed"],
            param1_label: "Row Bar Width",
            param2_label: "Refresh Speed",
            feat_labels: [
                "Show Memory Usage (MB)",
                "Show Relative Usage Bar",
                "Show 1-Click × End Task Button",
                "Show Process ID (PID)",
                "Filter Out Idle System Services",
                "Click Header to Open TaskMgr",
            ],
        },
        ExtWidgetId::RecycleBin => ExtWidgetFeatureSpec {
            mode_title: "Bin Layout",
            modes: ["Ring + Controls", "Minimal Orb", "Storage Gauge", "Detailed Card"],
            param1_label: "Fill Ring Size",
            param2_label: "Full Threshold MB",
            feat_labels: [
                "Show Exact Item Count",
                "Show Total Size (MB / GB)",
                "Show 1-Click Empty Bin Button",
                "Click Card to Open Recycle Bin",
                "Show Capacity Fill Ring",
                "Instant Silent Empty (No Popup)",
            ],
        },
    }
}
