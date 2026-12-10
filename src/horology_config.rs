//! Data-only Horology theme and per-part preferences retained for legacy INI compatibility.

//! Rendering, Direct2D caches and PBR dial generation are intentionally excluded.



#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(usize)]
pub enum HorologyTheme {
    RoyalOakSteel = 0,
    PatekMoonphase = 1,
    TourbillonGold = 2,
    DaytonaCeramic = 3,
    SubmarinerEmerald = 4,
    IwcPilotTitanium = 5,
    BreguetPorcelain = 6,
    ForgedCarbonMoto = 7,
    WalnutRegulator = 8,
    SapphireObsidian = 9,
}

impl HorologyTheme {
    pub const COUNT: usize = 10;

    pub const ALL: [HorologyTheme; 10] = [
        HorologyTheme::RoyalOakSteel,
        HorologyTheme::PatekMoonphase,
        HorologyTheme::TourbillonGold,
        HorologyTheme::DaytonaCeramic,
        HorologyTheme::SubmarinerEmerald,
        HorologyTheme::IwcPilotTitanium,
        HorologyTheme::BreguetPorcelain,
        HorologyTheme::ForgedCarbonMoto,
        HorologyTheme::WalnutRegulator,
        HorologyTheme::SapphireObsidian,
    ];

    #[inline]
    pub const fn idx(self) -> usize {
        self as usize
    }

    #[inline]
    pub fn from_idx(i: usize) -> Option<Self> {
        Self::ALL.get(i).copied()
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            HorologyTheme::RoyalOakSteel => "horo_royal_oak",
            HorologyTheme::PatekMoonphase => "horo_patek_moon",
            HorologyTheme::TourbillonGold => "horo_tourbillon_gold",
            HorologyTheme::DaytonaCeramic => "horo_daytona_ceramic",
            HorologyTheme::SubmarinerEmerald => "horo_submariner_emerald",
            HorologyTheme::IwcPilotTitanium => "horo_iwc_titanium",
            HorologyTheme::BreguetPorcelain => "horo_breguet_porcelain",
            HorologyTheme::ForgedCarbonMoto => "horo_forged_carbon",
            HorologyTheme::WalnutRegulator => "horo_walnut_regulator",
            HorologyTheme::SapphireObsidian => "horo_sapphire_obsidian",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "horo_royal_oak" | "royal_oak" | "royal_oak_steel" => Some(HorologyTheme::RoyalOakSteel),
            "horo_patek_moon" | "patek_moon" | "patek_moonphase" => {
                Some(HorologyTheme::PatekMoonphase)
            }
            "horo_tourbillon_gold" | "tourbillon_gold" | "tourbillon" => {
                Some(HorologyTheme::TourbillonGold)
            }
            "horo_daytona_ceramic" | "daytona_ceramic" | "daytona" => {
                Some(HorologyTheme::DaytonaCeramic)
            }
            "horo_submariner_emerald" | "submariner_emerald" | "submariner" => {
                Some(HorologyTheme::SubmarinerEmerald)
            }
            "horo_iwc_titanium" | "iwc_titanium" | "pilot_titanium" => {
                Some(HorologyTheme::IwcPilotTitanium)
            }
            "horo_breguet_porcelain" | "breguet_porcelain" | "porcelain" => {
                Some(HorologyTheme::BreguetPorcelain)
            }
            "horo_forged_carbon" | "forged_carbon" | "forged_carbon_moto" => {
                Some(HorologyTheme::ForgedCarbonMoto)
            }
            "horo_walnut_regulator" | "walnut_regulator" => Some(HorologyTheme::WalnutRegulator),
            "horo_sapphire_obsidian" | "sapphire_obsidian" | "obsidian_stealth" => {
                Some(HorologyTheme::SapphireObsidian)
            }
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            HorologyTheme::RoyalOakSteel => "Royal Oak Guilloché Steel",
            HorologyTheme::PatekMoonphase => "Patek Midnight Moonphase",
            HorologyTheme::TourbillonGold => "Tourbillon Skeleton Gold",
            HorologyTheme::DaytonaCeramic => "Daytona Ceramic Tachymeter",
            HorologyTheme::SubmarinerEmerald => "Submariner Emerald Oyster",
            HorologyTheme::IwcPilotTitanium => "IWC Pilot Titanium",
            HorologyTheme::BreguetPorcelain => "Breguet Porcelain Enamel",
            HorologyTheme::ForgedCarbonMoto => "Forged Carbon Motorsport",
            HorologyTheme::WalnutRegulator => "Walnut Desk Regulator",
            HorologyTheme::SapphireObsidian => "Sapphire Obsidian Stealth",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            HorologyTheme::RoyalOakSteel => {
                "Octagonal 316L steel • 8 hex screws & tapisserie waffle dial"
            }
            HorologyTheme::PatekMoonphase => {
                "18k rose gold • Cobalt sunburst enamel & live lunar disc"
            }
            HorologyTheme::TourbillonGold => {
                "Exposed live brass escapement • Smoked sapphire & ruby pivot"
            }
            HorologyTheme::DaytonaCeramic => {
                "Matte ceramic tachymeter • Panda sub-dials & red sweep hands"
            }
            HorologyTheme::SubmarinerEmerald => {
                "Knurled diver bezel • Sunburst emerald & cyclops aperture"
            }
            HorologyTheme::IwcPilotTitanium => {
                "Bead-blasted Grade-5 Ti • Tritium green & blue AR crystal"
            }
            HorologyTheme::BreguetPorcelain => {
                "Grand Feu ivory porcelain • Fluted coin rim & blued hands"
            }
            HorologyTheme::ForgedCarbonMoto => {
                "Marbled forged carbon • Allen bolts & racing-orange telemetry"
            }
            HorologyTheme::WalnutRegulator => {
                "Cathedral black walnut • Machined solid brass bezel & glass"
            }
            HorologyTheme::SapphireObsidian => {
                "Smoked sapphire crystal • Côtes de Genève gunmetal & platinum"
            }
        }
    }

    pub const fn badge(self) -> &'static str {
        match self {
            HorologyTheme::RoyalOakSteel => "316L",
            HorologyTheme::PatekMoonphase => "18K",
            HorologyTheme::TourbillonGold => "Live Gear",
            HorologyTheme::DaytonaCeramic => "Tachy",
            HorologyTheme::SubmarinerEmerald => "Diver",
            HorologyTheme::IwcPilotTitanium => "Ti-5",
            HorologyTheme::BreguetPorcelain => "Enamel",
            HorologyTheme::ForgedCarbonMoto => "Carbon",
            HorologyTheme::WalnutRegulator => "Walnut",
            HorologyTheme::SapphireObsidian => "Sapphire",
        }
    }

    /// Only Tourbillon Skeleton Gold runs an ambient escapement gear animation while idle.
    /// All other 9 Horology themes idle at 0 FPS.
    #[inline]
    pub const fn has_idle_motion(self) -> bool {
        matches!(self, HorologyTheme::TourbillonGold)
    }

    #[inline]
    pub const fn is_light_dial(self) -> bool {
        matches!(self, HorologyTheme::BreguetPorcelain)
    }

    pub const fn default_bezel_finish(self) -> HorologyBezelFinish {
        match self {
            HorologyTheme::RoyalOakSteel => HorologyBezelFinish::BrushedSteel,
            HorologyTheme::PatekMoonphase => HorologyBezelFinish::RoseGold,
            HorologyTheme::TourbillonGold => HorologyBezelFinish::SolidBrass,
            HorologyTheme::DaytonaCeramic => HorologyBezelFinish::MatteCeramic,
            HorologyTheme::SubmarinerEmerald => HorologyBezelFinish::DiverKnurled,
            HorologyTheme::IwcPilotTitanium => HorologyBezelFinish::BeadTitanium,
            HorologyTheme::BreguetPorcelain => HorologyBezelFinish::FlutedCoin,
            HorologyTheme::ForgedCarbonMoto => HorologyBezelFinish::ForgedCarbon,
            HorologyTheme::WalnutRegulator => HorologyBezelFinish::SolidBrass,
            HorologyTheme::SapphireObsidian => HorologyBezelFinish::Platinum,
        }
    }

    pub const fn default_dial_finish(self) -> HorologyDialFinish {
        match self {
            HorologyTheme::RoyalOakSteel => HorologyDialFinish::TapisserieGuilloche,
            HorologyTheme::PatekMoonphase => HorologyDialFinish::SunburstEnamel,
            HorologyTheme::TourbillonGold => HorologyDialFinish::SmokedSkeleton,
            HorologyTheme::DaytonaCeramic => HorologyDialFinish::MatteAviation,
            HorologyTheme::SubmarinerEmerald => HorologyDialFinish::SunburstEnamel,
            HorologyTheme::IwcPilotTitanium => HorologyDialFinish::MatteAviation,
            HorologyTheme::BreguetPorcelain => HorologyDialFinish::PorcelainIvory,
            HorologyTheme::ForgedCarbonMoto => HorologyDialFinish::ForgedCarbonFlake,
            HorologyTheme::WalnutRegulator => HorologyDialFinish::CathedralWalnut,
            HorologyTheme::SapphireObsidian => HorologyDialFinish::CotesDeGeneve,
        }
    }

    /// Default (bezel_rgb, dial_rgb, hands_rgb, lume_rgb, jewel_rgb) for each Horology theme.
    pub const fn default_colors(self) -> (u32, u32, u32, u32, u32) {
        match self {
            HorologyTheme::RoyalOakSteel => (0xCFD8E3, 0x152746, 0xF4F8FF, 0x7CE0FF, 0xD8244E),
            HorologyTheme::PatekMoonphase => (0xE8AC78, 0x0E1F44, 0xFCE0B0, 0xF7C972, 0xDE2452),
            HorologyTheme::TourbillonGold => (0xE2BC5E, 0x10131A, 0xFFE082, 0xF7BE4E, 0xF02454),
            HorologyTheme::DaytonaCeramic => (0x1B1E26, 0x0D0F14, 0xF4F7FC, 0xF23044, 0xF23044),
            HorologyTheme::SubmarinerEmerald => (0xD2DBE5, 0x0B543C, 0xF4FCF8, 0x5CF2E0, 0x32F2B4),
            HorologyTheme::IwcPilotTitanium => (0x6B7480, 0x14191D, 0xEEF5FA, 0x8EF56C, 0xFF7426),
            HorologyTheme::BreguetPorcelain => (0xCFD7E2, 0xFAF5E8, 0x16428A, 0x1B4EA0, 0xC8224A),
            HorologyTheme::ForgedCarbonMoto => (0x20232B, 0x0E1015, 0xF2F6FA, 0xFF5E1A, 0xFF5E1A),
            HorologyTheme::WalnutRegulator => (0xDFB452, 0x3D210E, 0xFFF3D6, 0xE8BE5E, 0xCC3B2E),
            HorologyTheme::SapphireObsidian => (0x8FD8FF, 0x0B1528, 0xECF6FF, 0x4BE8FF, 0x9C78FF),
        }
    }

    pub const fn default_fonts(self) -> (&'static str, &'static str, &'static str, &'static str) {
        match self {
            HorologyTheme::RoyalOakSteel => {
                ("Bahnschrift SemiBold", "Georgia", "Bahnschrift Bold", "SF Pro Display")
            }
            HorologyTheme::PatekMoonphase => {
                ("Bodoni MT", "Edwardian Script ITC", "Georgia", "Palatino Linotype")
            }
            HorologyTheme::TourbillonGold => {
                ("Bodoni MT", "Georgia", "Bahnschrift SemiBold", "Palatino Linotype")
            }
            HorologyTheme::DaytonaCeramic => {
                ("Bahnschrift Bold", "SF Pro Display", "Bahnschrift Bold", "Cascadia Mono")
            }
            HorologyTheme::SubmarinerEmerald => {
                ("Bahnschrift SemiBold", "SF Pro Display", "Bahnschrift Bold", "SF Pro Display")
            }
            HorologyTheme::IwcPilotTitanium => {
                ("Bahnschrift Bold", "Cascadia Mono", "Bahnschrift Bold", "Cascadia Mono")
            }
            HorologyTheme::BreguetPorcelain => {
                ("Bodoni MT", "Edwardian Script ITC", "Georgia", "Palatino Linotype")
            }
            HorologyTheme::ForgedCarbonMoto => {
                ("Bahnschrift Bold", "Cascadia Mono", "Bahnschrift Bold", "Cascadia Mono")
            }
            HorologyTheme::WalnutRegulator => {
                ("Bodoni MT", "Georgia", "Segoe UI Semibold", "Palatino Linotype")
            }
            HorologyTheme::SapphireObsidian => {
                ("SF Pro Display", "Segoe UI Light", "Bahnschrift SemiBold", "Cascadia Mono")
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum HorologyBezelFinish {
    BrushedSteel = 0,
    RoseGold = 1,
    MatteCeramic = 2,
    DiverKnurled = 3,
    BeadTitanium = 4,
    FlutedCoin = 5,
    ForgedCarbon = 6,
    SolidBrass = 7,
    Platinum = 8,
}

impl HorologyBezelFinish {
    pub const ALL: [HorologyBezelFinish; 9] = [
        HorologyBezelFinish::BrushedSteel,
        HorologyBezelFinish::RoseGold,
        HorologyBezelFinish::MatteCeramic,
        HorologyBezelFinish::DiverKnurled,
        HorologyBezelFinish::BeadTitanium,
        HorologyBezelFinish::FlutedCoin,
        HorologyBezelFinish::ForgedCarbon,
        HorologyBezelFinish::SolidBrass,
        HorologyBezelFinish::Platinum,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            HorologyBezelFinish::BrushedSteel => "steel",
            HorologyBezelFinish::RoseGold => "rose_gold",
            HorologyBezelFinish::MatteCeramic => "ceramic",
            HorologyBezelFinish::DiverKnurled => "diver",
            HorologyBezelFinish::BeadTitanium => "titanium",
            HorologyBezelFinish::FlutedCoin => "fluted",
            HorologyBezelFinish::ForgedCarbon => "carbon",
            HorologyBezelFinish::SolidBrass => "brass",
            HorologyBezelFinish::Platinum => "platinum",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "steel" | "brushed_steel" => Some(HorologyBezelFinish::BrushedSteel),
            "rose_gold" | "rosegold" => Some(HorologyBezelFinish::RoseGold),
            "ceramic" | "matte_ceramic" => Some(HorologyBezelFinish::MatteCeramic),
            "diver" | "diver_knurled" => Some(HorologyBezelFinish::DiverKnurled),
            "titanium" | "bead_titanium" => Some(HorologyBezelFinish::BeadTitanium),
            "fluted" | "fluted_coin" => Some(HorologyBezelFinish::FlutedCoin),
            "carbon" | "forged_carbon" => Some(HorologyBezelFinish::ForgedCarbon),
            "brass" | "solid_brass" => Some(HorologyBezelFinish::SolidBrass),
            "platinum" => Some(HorologyBezelFinish::Platinum),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            HorologyBezelFinish::BrushedSteel => "316L Steel",
            HorologyBezelFinish::RoseGold => "Rose Gold",
            HorologyBezelFinish::MatteCeramic => "Ceramic",
            HorologyBezelFinish::DiverKnurled => "Diver",
            HorologyBezelFinish::BeadTitanium => "Titanium",
            HorologyBezelFinish::FlutedCoin => "Fluted",
            HorologyBezelFinish::ForgedCarbon => "Carbon",
            HorologyBezelFinish::SolidBrass => "Brass",
            HorologyBezelFinish::Platinum => "Platinum",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(usize)]
pub enum HorologyDialFinish {
    TapisserieGuilloche = 0,
    SunburstEnamel = 1,
    CotesDeGeneve = 2,
    PorcelainIvory = 3,
    ForgedCarbonFlake = 4,
    MatteAviation = 5,
    CathedralWalnut = 6,
    SmokedSkeleton = 7,
}

impl HorologyDialFinish {
    pub const COUNT: usize = 8;

    pub const ALL: [HorologyDialFinish; 8] = [
        HorologyDialFinish::TapisserieGuilloche,
        HorologyDialFinish::SunburstEnamel,
        HorologyDialFinish::CotesDeGeneve,
        HorologyDialFinish::PorcelainIvory,
        HorologyDialFinish::ForgedCarbonFlake,
        HorologyDialFinish::MatteAviation,
        HorologyDialFinish::CathedralWalnut,
        HorologyDialFinish::SmokedSkeleton,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            HorologyDialFinish::TapisserieGuilloche => "tapisserie",
            HorologyDialFinish::SunburstEnamel => "sunburst",
            HorologyDialFinish::CotesDeGeneve => "geneve",
            HorologyDialFinish::PorcelainIvory => "porcelain",
            HorologyDialFinish::ForgedCarbonFlake => "carbon_flake",
            HorologyDialFinish::MatteAviation => "aviation",
            HorologyDialFinish::CathedralWalnut => "walnut",
            HorologyDialFinish::SmokedSkeleton => "skeleton",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "tapisserie" | "guilloche" => Some(HorologyDialFinish::TapisserieGuilloche),
            "sunburst" | "enamel" => Some(HorologyDialFinish::SunburstEnamel),
            "geneve" | "cotes" => Some(HorologyDialFinish::CotesDeGeneve),
            "porcelain" | "ivory" => Some(HorologyDialFinish::PorcelainIvory),
            "carbon_flake" | "carbon" => Some(HorologyDialFinish::ForgedCarbonFlake),
            "aviation" | "matte" => Some(HorologyDialFinish::MatteAviation),
            "walnut" | "wood" => Some(HorologyDialFinish::CathedralWalnut),
            "skeleton" | "smoked" => Some(HorologyDialFinish::SmokedSkeleton),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            HorologyDialFinish::TapisserieGuilloche => "Guilloché",
            HorologyDialFinish::SunburstEnamel => "Sunburst",
            HorologyDialFinish::CotesDeGeneve => "Genève",
            HorologyDialFinish::PorcelainIvory => "Porcelain",
            HorologyDialFinish::ForgedCarbonFlake => "Carbon",
            HorologyDialFinish::MatteAviation => "Aviation",
            HorologyDialFinish::CathedralWalnut => "Walnut",
            HorologyDialFinish::SmokedSkeleton => "Skeleton",
        }
    }
}

/// Independent per-widget Horology material & hardware customization config.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HorologyPartConfig {
    pub bezel_finish: Option<HorologyBezelFinish>,
    pub bezel_rgb: Option<u32>,
    pub dial_finish: Option<HorologyDialFinish>,
    pub dial_rgb: Option<u32>,
    pub hands_rgb: Option<u32>,
    pub lume_rgb: Option<u32>,
    pub glare_pct: u8,
    pub show_screws: bool,
    pub show_needle_shadows: bool,
}

impl Default for HorologyPartConfig {
    fn default() -> Self {
        Self {
            bezel_finish: None,
            bezel_rgb: None,
            dial_finish: None,
            dial_rgb: None,
            hands_rgb: None,
            lume_rgb: None,
            glare_pct: 75,
            show_screws: true,
            show_needle_shadows: true,
        }
    }
}

impl HorologyPartConfig {

    pub fn is_default(self) -> bool {
        self == Self::default()
    }

    pub fn to_csv(self) -> String {
        let fmt_opt_rgb = |opt: Option<u32>| match opt {
            Some(c) => format!("0x{:06X}", c & 0x00FF_FFFF),
            None => "-".to_string(),
        };
        format!(
            "{},{},{},{},{},{},{},{},{}",
            self.bezel_finish.map(|f| f.as_str()).unwrap_or("-"),
            fmt_opt_rgb(self.bezel_rgb),
            self.dial_finish.map(|f| f.as_str()).unwrap_or("-"),
            fmt_opt_rgb(self.dial_rgb),
            fmt_opt_rgb(self.hands_rgb),
            fmt_opt_rgb(self.lume_rgb),
            self.glare_pct.min(100),
            if self.show_screws { 1 } else { 0 },
            if self.show_needle_shadows { 1 } else { 0 },
        )
    }

    pub fn from_csv(s: &str) -> Self {
        let mut out = Self::default();
        let parts: Vec<&str> = s.split(',').collect();
        if parts.is_empty() {
            return out;
        }
        let parse_rgb = |raw: Option<&&str>| -> Option<u32> {
            let t = raw?.trim();
            if t.is_empty() || t == "-" || t.eq_ignore_ascii_case("none") {
                return None;
            }
            let hex = t.trim_start_matches("0x").trim_start_matches("0X");
            u32::from_str_radix(hex, 16).ok().map(|c| c & 0x00FF_FFFF)
        };
        if let Some(bf) = parts.first().and_then(|v| HorologyBezelFinish::from_str(v)) {
            out.bezel_finish = Some(bf);
        }
        out.bezel_rgb = parse_rgb(parts.get(1));
        if let Some(df) = parts.get(2).and_then(|v| HorologyDialFinish::from_str(v)) {
            out.dial_finish = Some(df);
        }
        out.dial_rgb = parse_rgb(parts.get(3));
        out.hands_rgb = parse_rgb(parts.get(4));
        out.lume_rgb = parse_rgb(parts.get(5));
        if let Some(g) = parts.get(6).and_then(|v| v.trim().parse::<u8>().ok()) {
            out.glare_pct = g.min(100);
        }
        if let Some(sc) = parts.get(7) {
            out.show_screws = sc.trim() != "0";
        }
        if let Some(sh) = parts.get(8) {
            out.show_needle_shadows = sh.trim() != "0";
        }
        out
    }

}

