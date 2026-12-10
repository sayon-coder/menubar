//! Configuration migration types retained for old AutumnDeck INI files.
//! No desktop-widget windows, rendering, polling or worker threads live in this module.

use crate::config::{ClockAlign, ClockElemTransform, TaskbarVizStyle};
use crate::horology_pbr::HorologyPartConfig;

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

impl ExtWidgetId {
    pub const ALL: [Self; EXT_WIDGET_COUNT] = [
        Self::Weather, Self::SearchBar, Self::Greeting, Self::Network, Self::Gpu,
        Self::AudioSwitcher, Self::Notes, Self::Calendar, Self::Pomodoro, Self::WorldClock,
        Self::Clipboard, Self::Drives, Self::Processes, Self::RecycleBin,
    ];

    pub const fn idx(self) -> usize { self as usize }
    pub fn from_idx(index: usize) -> Option<Self> { Self::ALL.get(index).copied() }

    fn default_pos(self) -> (i32, i32) {
        match self {
            Self::Weather => (58, 300), Self::SearchBar => (392, 36),
            Self::Greeting => (392, 98), Self::Network => (58, 460),
            Self::Gpu => (58, 590), Self::AudioSwitcher => (920, 36),
            Self::Notes => (392, 178), Self::Calendar => (392, 366),
            Self::Pomodoro => (392, 574), Self::WorldClock => (666, 178),
            Self::Clipboard => (666, 596), Self::Drives => (666, 314),
            Self::Processes => (666, 452), Self::RecycleBin => (920, 166),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExtWidgetTheme {
    HoroRoyalOak, HoroPatekMoon, HoroTourbillonGold, HoroDaytonaCeramic,
    HoroSubmarinerEmerald, HoroIwcTitanium, HoroBreguetPorcelain, HoroForgedCarbon,
    HoroWalnutRegulator, HoroSapphireObsidian,
    CrystalWater, RainWindowGlass, BrushedTitanium, WarmHiFiBrass, AbyssalTrench,
    GlacierIce, SaddleLeather, ZenCalmMist, CarbonStealth, GoldenHourHorizon,
    SwissChronograph, CarraraMarble, WinterSnow, HearthFire, LiquidWater,
    SakuraWind, CosmicLens, TeslaPlasma, AutumnCrystal, NordicMinimal,
    FloatingIsland, CelestialSunDial, EditorialSerif, CyberHud, NeonMatrix,
}

impl ExtWidgetTheme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HoroRoyalOak => "horo_royal_oak",
            Self::HoroPatekMoon => "horo_patek_moon",
            Self::HoroTourbillonGold => "horo_tourbillon_gold",
            Self::HoroDaytonaCeramic => "horo_daytona_ceramic",
            Self::HoroSubmarinerEmerald => "horo_submariner_emerald",
            Self::HoroIwcTitanium => "horo_iwc_titanium",
            Self::HoroBreguetPorcelain => "horo_breguet_porcelain",
            Self::HoroForgedCarbon => "horo_forged_carbon",
            Self::HoroWalnutRegulator => "horo_walnut_regulator",
            Self::HoroSapphireObsidian => "horo_sapphire_obsidian",
            Self::CrystalWater => "crystal_water",
            Self::RainWindowGlass => "rain_window",
            Self::BrushedTitanium => "brushed_titanium",
            Self::WarmHiFiBrass => "warm_hifi_brass",
            Self::AbyssalTrench => "abyssal_trench",
            Self::GlacierIce => "glacier_ice",
            Self::SaddleLeather => "saddle_leather",
            Self::ZenCalmMist => "zen_calm_mist",
            Self::CarbonStealth => "carbon_stealth",
            Self::GoldenHourHorizon => "golden_hour_horizon",
            Self::SwissChronograph => "swiss_chronograph",
            Self::CarraraMarble => "carrara_marble",
            Self::WinterSnow => "winter_snow",
            Self::HearthFire => "hearth_fire",
            Self::LiquidWater => "liquid_water",
            Self::SakuraWind => "sakura_wind",
            Self::CosmicLens => "cosmic_lens",
            Self::TeslaPlasma => "tesla_plasma",
            Self::AutumnCrystal => "autumn_crystal",
            Self::NordicMinimal => "nordic_minimal",
            Self::FloatingIsland => "floating_island",
            Self::CelestialSunDial => "celestial_sun_dial",
            Self::EditorialSerif => "editorial_serif",
            Self::CyberHud => "cyber_hud",
            Self::NeonMatrix => "neon_matrix",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "horo_royal_oak" | "royal_oak_steel" => Self::HoroRoyalOak,
            "horo_patek_moon" | "patek_moonphase" => Self::HoroPatekMoon,
            "horo_tourbillon_gold" | "tourbillon_gold" => Self::HoroTourbillonGold,
            "horo_daytona_ceramic" | "daytona_ceramic" => Self::HoroDaytonaCeramic,
            "horo_submariner_emerald" | "submariner_emerald" => Self::HoroSubmarinerEmerald,
            "horo_iwc_titanium" | "iwc_pilot_titanium" => Self::HoroIwcTitanium,
            "horo_breguet_porcelain" | "breguet_porcelain" => Self::HoroBreguetPorcelain,
            "horo_forged_carbon" | "forged_carbon_moto" => Self::HoroForgedCarbon,
            "horo_walnut_regulator" | "walnut_regulator" => Self::HoroWalnutRegulator,
            "horo_sapphire_obsidian" | "sapphire_obsidian" => Self::HoroSapphireObsidian,
            "crystal_water" | "real_water" => Self::CrystalWater,
            "rain_window" | "rainy_windowpane" => Self::RainWindowGlass,
            "brushed_titanium" | "titanium" => Self::BrushedTitanium,
            "warm_hifi_brass" | "hifi_brass" | "walnut_brass" => Self::WarmHiFiBrass,
            "abyssal_trench" | "deep_abyssal" => Self::AbyssalTrench,
            "glacier_ice" | "nordic_ice" => Self::GlacierIce,
            "saddle_leather" | "leather" => Self::SaddleLeather,
            "zen_calm_mist" | "zen_calm" | "alpine_forest_mist" => Self::ZenCalmMist,
            "carbon_stealth" | "carbon" => Self::CarbonStealth,
            "golden_hour_horizon" | "golden_hour" => Self::GoldenHourHorizon,
            "swiss_chronograph" | "horology" => Self::SwissChronograph,
            "carrara_marble" | "marble" => Self::CarraraMarble,
            "winter_snow" | "snow" => Self::WinterSnow,
            "hearth_fire" | "fire" => Self::HearthFire,
            "liquid_water" | "water" => Self::LiquidWater,
            "sakura_wind" | "sakura" => Self::SakuraWind,
            "cosmic_lens" | "cosmic" => Self::CosmicLens,
            "tesla_plasma" | "plasma" => Self::TeslaPlasma,
            "nordic_minimal" | "minimal" => Self::NordicMinimal,
            "floating_island" | "island" => Self::FloatingIsland,
            "celestial_sun_dial" | "sun_dial" | "celestial" => Self::CelestialSunDial,
            "editorial_serif" | "editorial" => Self::EditorialSerif,
            "cyber_hud" | "cyber" => Self::CyberHud,
            "neon_matrix" | "neon" => Self::NeonMatrix,
            _ => Self::AutumnCrystal,
        }
    }

    pub fn hover_fx_preset(self) -> TaskbarVizStyle {
        match self {
            Self::CrystalWater | Self::LiquidWater => TaskbarVizStyle::HoverWater,
            Self::WinterSnow => TaskbarVizStyle::HoverSnow,
            Self::HearthFire => TaskbarVizStyle::HoverFire,
            Self::SakuraWind => TaskbarVizStyle::HoverSakura,
            Self::CosmicLens => TaskbarVizStyle::HoverCosmic,
            Self::TeslaPlasma => TaskbarVizStyle::HoverPlasma,
            _ => TaskbarVizStyle::Off,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExtFontStyle {
    DefaultSans = 0, EditorialSerif = 1, CondensedBold = 2,
    CyberMono = 3, CalligraphyScript = 4, GeometricBold = 5,
}

impl ExtFontStyle {
    pub fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::EditorialSerif, 2 => Self::CondensedBold,
            3 => Self::CyberMono, 4 => Self::CalligraphyScript,
            5 => Self::GeometricBold, _ => Self::DefaultSans,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ExtWidgetConfig {
    pub enabled: bool,
    pub x: i32,
    pub y: i32,
    pub theme: ExtWidgetTheme,
    pub scale_pct: u8,
    pub width_pct: u8,
    pub corner_radius: u8,
    pub padding: u8,
    pub align: ClockAlign,
    pub show_header: bool,
    pub show_primary: bool,
    pub show_icon: bool,
    pub show_dividers: bool,
    pub show_footer: bool,
    pub compact_mode: bool,
    pub mode_idx: u8,
    pub param1_pct: u8,
    pub param2_pct: u8,
    pub feats: [bool; 6],
    pub show_plate: bool,
    pub glass_alpha: u8,
    pub rim_alpha: u8,
    pub rim_width_tenths: u8,
    pub show_shadow: bool,
    pub match_wallpaper: bool,
    pub use_custom_color: bool,
    pub accent_rgb: u32,
    pub text_rgb: u32,
    pub bg_rgb: u32,
    pub font_style: ExtFontStyle,
    pub custom_font: String,
    pub font_scale_pct: u8,
    pub hover_fx: TaskbarVizStyle,
    pub elem_transforms: [ClockElemTransform; 6],
    pub elem_fonts: [String; 6],
    pub horology: HorologyPartConfig,
}

impl ExtWidgetConfig {
    pub fn default_for(id: ExtWidgetId) -> Self {
        let (x, y) = id.default_pos();
        Self {
            enabled: false, x, y, theme: ExtWidgetTheme::AutumnCrystal,
            scale_pct: 100, width_pct: 100, corner_radius: 18, padding: 14,
            align: ClockAlign::Left, show_header: true, show_primary: true,
            show_icon: true, show_dividers: true, show_footer: true, compact_mode: false,
            mode_idx: 0, param1_pct: 65, param2_pct: 60,
            feats: [true, true, true, true, false, true], show_plate: true,
            glass_alpha: 62, rim_alpha: 135, rim_width_tenths: 12,
            show_shadow: true, match_wallpaper: false, use_custom_color: false,
            accent_rgb: 0xF5A642, text_rgb: 0xFFF3DC, bg_rgb: 0x16100C,
            font_style: ExtFontStyle::DefaultSans, custom_font: String::new(),
            font_scale_pct: 100, hover_fx: TaskbarVizStyle::Off,
            elem_transforms: [ClockElemTransform::default(); 6],
            elem_fonts: std::array::from_fn(|_| String::new()),
            horology: HorologyPartConfig::default(),
        }
    }

    pub fn to_csv(&self) -> String {
        let b = |v: bool| if v { 1 } else { 0 };
        let cf_clean = self.custom_font.replace([',', '\r', '\n'], "");
        format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},0x{:06X},0x{:06X},0x{:06X},{},{},{},{}",
            b(self.enabled), self.x, self.y, self.theme.as_str(),
            self.scale_pct, self.width_pct, self.corner_radius, self.padding,
            self.align.as_str(), b(self.show_header), b(self.show_icon),
            b(self.show_dividers), b(self.show_footer), b(self.compact_mode),
            self.mode_idx, self.param1_pct, self.param2_pct,
            (0..6).fold(0u8, |acc, i| acc | (if self.feats[i] { 1 << i } else { 0 })),
            b(self.show_plate), self.glass_alpha, self.rim_alpha,
            self.rim_width_tenths, b(self.show_shadow), b(self.match_wallpaper),
            b(self.use_custom_color), self.font_style as u8,
            self.accent_rgb & 0x00FF_FFFF, self.text_rgb & 0x00FF_FFFF,
            self.bg_rgb & 0x00FF_FFFF, self.font_scale_pct, b(self.show_primary),
            self.hover_fx.as_str(), cf_clean
        )
    }

    pub fn from_csv(id: ExtWidgetId, s: &str) -> Self {
        let mut c = Self::default_for(id);
        let p: Vec<&str> = s.split(',').collect();
        if p.len() < 30 { return c; }
        let pb = |idx: usize| p.get(idx).map(|v| v.trim() == "1").unwrap_or(false);
        let pu8 = |idx: usize, def: u8| p.get(idx).and_then(|v| v.trim().parse::<u8>().ok()).unwrap_or(def);
        let pi32 = |idx: usize, def: i32| p.get(idx).and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(def);
        let phex = |idx: usize, def: u32| p.get(idx).and_then(|v| {
            let t = v.trim().trim_start_matches("0x").trim_start_matches("0X");
            u32::from_str_radix(t, 16).ok()
        }).unwrap_or(def);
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
        for i in 0..6 { c.feats[i] = (mask & (1 << i)) != 0; }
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
        c.hover_fx = p.get(31).copied().map(TaskbarVizStyle::from_str)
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
        (false, "Customize desktop widgets".to_string()),
        (false, "Focus session - 25m sprint".to_string()),
    ]
}

pub fn default_world_clock_cities() -> [String; 4] {
    ["New York".into(), "London".into(), "Tokyo".into(), "Sydney".into()]
}
