use std::str::FromStr;

use serde::{Deserialize, Serialize};
use strum_macros::{Display, EnumString, IntoStaticStr};
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;

pub enum ColosseumOrXd {
    Colosseum,
    XD,
    Indeterminate,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "specta", specta(rename = "OriginGameStr"))]
#[derive(
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Clone,
    Copy,
    Serialize,
    Deserialize,
    EnumString,
    IntoStaticStr,
)]
#[repr(u8)]
pub enum OriginGame {
    #[default]
    Invalid0,
    Sapphire,
    Ruby,
    Emerald,
    FireRed,
    LeafGreen,
    Invalid6,
    HeartGold,
    SoulSilver,
    Invalid9,
    Diamond,
    Pearl,
    Platinum,
    Invalid13,
    Invalid14,
    ColosseumXd,
    BattleRevolution,
    Invalid17,
    Invalid18,
    Invalid19,
    White,
    Black,
    White2,
    Black2,
    X,
    Y,
    AlphaSapphire,
    OmegaRuby,
    Invalid28,
    Invalid29,
    Sun,
    Moon,
    UltraSun,
    UltraMoon,
    Go,
    Red,
    BlueGreen,
    BlueJpn,
    Yellow,
    Gold,
    Silver,
    Crystal,
    LetsGoPikachu,
    LetsGoEevee,
    Sword,
    Shield,
    Home,
    LegendsArceus,
    BrilliantDiamond,
    ShiningPearl,
    Scarlet,
    Violet,
    LegendsZa,
    Invalid53,
    Invalid54,
    Invalid55,
    FireRedSwitch,
    LeafGreenSwitch,

    // Rom hacks
    PolishedCrystal

}

impl OriginGame {
    pub fn try_from_u8(value: u8) -> Option<Self> {
        let origin = Self::from(value);
        if origin == Self::Invalid0 {
            None
        } else {
            Some(origin)
        }
    }

    pub const fn game_name_full(&self) -> &'static str {
        match *self {
            Self::Red => "Red",
            Self::BlueGreen => "Blue/Green",
            Self::BlueJpn => "Blue (Japan)",
            Self::Yellow => "Yellow",
            Self::Gold => "Gold",
            Self::Silver => "Silver",
            Self::Crystal => "Crystal",
            Self::Ruby => "Ruby",
            Self::Sapphire => "Sapphire",
            Self::Emerald => "Emerald",
            Self::FireRed => "FireRed",
            Self::LeafGreen => "LeafGreen",
            Self::ColosseumXd => "Colosseum/XD",
            Self::Diamond => "Diamond",
            Self::Pearl => "Pearl",
            Self::Platinum => "Platinum",
            Self::HeartGold => "HeartGold",
            Self::SoulSilver => "SoulSilver",
            Self::BattleRevolution => "Battle Revolution",
            Self::Black => "Black",
            Self::White => "White",
            Self::Black2 => "Black 2",
            Self::White2 => "White 2",
            Self::X => "X",
            Self::Y => "Y",
            Self::OmegaRuby => "Omega Ruby",
            Self::AlphaSapphire => "Alpha Sapphire",
            Self::Go => "Go",
            Self::Sun => "Sun",
            Self::Moon => "Moon",
            Self::UltraSun => "Ultra Sun",
            Self::UltraMoon => "Ultra Moon",
            Self::LetsGoPikachu => "Let's Go Pikachu",
            Self::LetsGoEevee => "Let's Go Eevee",
            Self::Sword => "Sword",
            Self::Shield => "Shield",
            Self::Home => "Home",
            Self::LegendsArceus => "Legends: Arceus",
            Self::BrilliantDiamond => "Brilliant Diamond",
            Self::ShiningPearl => "Shining Pearl",
            Self::Scarlet => "Scarlet",
            Self::Violet => "Violet",
            Self::LegendsZa => "Legends: Z-A",
            Self::FireRedSwitch => "FireRed (Switch)",
            Self::LeafGreenSwitch => "LeafGreen (Switch)",
            Self::Invalid0 => "Invalid (0)",
            Self::Invalid6 => "Invalid (6)",
            Self::Invalid9 => "Invalid (9)",
            Self::Invalid13 => "Invalid (13)",
            Self::Invalid14 => "Invalid (14)",
            Self::Invalid17 => "Invalid (17)",
            Self::Invalid18 => "Invalid (18)",
            Self::Invalid19 => "Invalid (19)",
            Self::Invalid28 => "Invalid (28)",
            Self::Invalid29 => "Invalid (29)",
            Self::Invalid53 => "Invalid (53)",
            Self::Invalid54 => "Invalid (54)",
            Self::Invalid55 => "Invalid (55)",
            OriginGame::PolishedCrystal => "Polished Crystal"
        }
    }

    pub const fn game_name_short(&self) -> &'static str {
        match *self {
            Self::BlueJpn => "Blue (JPN)",
            Self::BattleRevolution => "Battle Rev.",
            Self::OmegaRuby => "Ω Ruby",
            Self::AlphaSapphire => "α Sapphire",
            Self::LetsGoPikachu => "L.G. Pikachu",
            Self::LetsGoEevee => "L.G. Eevee",
            Self::LegendsArceus => "Leg.: Arceus",
            Self::BrilliantDiamond => "Brill. Diamond",
            Self::ShiningPearl => "Shin. Pearl",
            Self::LegendsZa => "Leg.: Z-A",
            _ => self.game_name_full(),
        }
    }
    pub const fn generation(&self) -> Generation {
        use OriginGame::*;
        match *self {
            Red | BlueGreen | BlueJpn | Yellow => Generation::G1,
            Gold | Silver | Crystal | PolishedCrystal => Generation::G2,
            Ruby | Sapphire | Emerald | FireRed | LeafGreen | ColosseumXd | FireRedSwitch
            | LeafGreenSwitch => Generation::G3,
            Diamond | Pearl | Platinum | HeartGold | SoulSilver | BattleRevolution => {
                Generation::G4
            }
            Black | White | Black2 | White2 => Generation::G5,
            X | Y | OmegaRuby | AlphaSapphire => Generation::G6,
            Sun | Moon | UltraSun | UltraMoon | LetsGoPikachu | LetsGoEevee => Generation::G7,
            Sword | Shield | LegendsArceus | BrilliantDiamond | ShiningPearl => Generation::G8,
            Scarlet | Violet | LegendsZa => Generation::G9,
            Go | Home => Generation::None,

            _ => Generation::None,
        }
    }

    pub const fn game_setting(&self) -> Option<GameSetting> {
        use OriginGame::*;
        match *self {
            Red | BlueGreen | BlueJpn | Yellow => Some(GameSetting::Kanto),
            FireRed | LeafGreen | FireRedSwitch | LeafGreenSwitch => Some(GameSetting::Kanto),
            LetsGoPikachu | LetsGoEevee => Some(GameSetting::Kanto),

            Gold | Silver | Crystal => Some(GameSetting::Johto),
            HeartGold | SoulSilver => Some(GameSetting::Johto),

            Ruby | Sapphire | Emerald => Some(GameSetting::Hoenn),
            OmegaRuby | AlphaSapphire => Some(GameSetting::Hoenn),

            ColosseumXd => Some(GameSetting::Orre),

            Diamond | Pearl | Platinum => Some(GameSetting::Sinnoh),
            BrilliantDiamond | ShiningPearl => Some(GameSetting::Sinnoh),

            Black | White | Black2 | White2 => Some(GameSetting::Unova),

            X | Y => Some(GameSetting::Kalos),
            Sun | Moon | UltraSun | UltraMoon => Some(GameSetting::Alola),

            Sword | Shield => Some(GameSetting::Galar),
            LegendsArceus => Some(GameSetting::Hisui),

            Scarlet | Violet => Some(GameSetting::Paldea),
            LegendsZa => Some(GameSetting::Kalos),

            Go => Some(GameSetting::PokemonGo),
            BattleRevolution | Home => None,

            PolishedCrystal => Some(GameSetting::Johto),

            _ => None,
        }
    }

    pub const fn gamecube_index(&self) -> Option<u8> {
        match *self {
            Self::FireRed | Self::FireRedSwitch => Some(1),
            Self::LeafGreen | Self::LeafGreenSwitch => Some(2),
            Self::Sapphire => Some(8),
            Self::Ruby => Some(9),
            Self::Emerald => Some(10),
            Self::ColosseumXd => Some(11),
            Self::BattleRevolution => Some(12),
            _ => None,
        }
    }

    pub const fn mark(&self) -> Option<OriginMark> {
        use OriginGame::*;
        match *self {
            Red | BlueGreen | BlueJpn | Yellow => Some(OriginMark::GameBoy),
            Gold | Silver | Crystal | PolishedCrystal => Some(OriginMark::GameBoy),

            Ruby | Sapphire | Emerald | FireRed | LeafGreen | FireRedSwitch | LeafGreenSwitch => {
                Some(OriginMark::GameBoyAdvance)
            }
            ColosseumXd => Some(OriginMark::GameCube),

            Diamond | Pearl | Platinum | HeartGold | SoulSilver => Some(OriginMark::NintendoDs),
            Black | White | Black2 | White2 => Some(OriginMark::NintendoDsi),

            X | Y | OmegaRuby | AlphaSapphire => Some(OriginMark::Pentagon),
            Sun | Moon | UltraSun | UltraMoon => Some(OriginMark::Alola),

            LetsGoPikachu | LetsGoEevee => Some(OriginMark::LetsGo),

            Sword | Shield => Some(OriginMark::Galar),
            LegendsArceus => Some(OriginMark::Hisui),
            BrilliantDiamond | ShiningPearl => Some(OriginMark::Bdsp),

            Scarlet | Violet => Some(OriginMark::Tera),
            LegendsZa => Some(OriginMark::Mega),

            Go => Some(OriginMark::Go),
            _ => None,
        }
    }

    pub const fn logo(&self) -> Option<&'static str> {
        match *self {
            Self::Red => Some("Red"),
            Self::BlueGreen => Some("BlueGreen"),
            Self::BlueJpn => Some("BlueJpn"),
            Self::Yellow => Some("Yellow"),
            Self::Gold => Some("Gold"),
            Self::Silver => Some("Silver"),
            Self::Crystal => Some("Crystal"),
            Self::Ruby => Some("Ruby"),
            Self::Sapphire => Some("Sapphire"),
            Self::Emerald => Some("Emerald"),
            Self::FireRed | Self::FireRedSwitch => Some("FireRed"),
            Self::LeafGreen | Self::LeafGreenSwitch => Some("LeafGreen"),
            Self::ColosseumXd => Some("ColosseumXd"),
            Self::Diamond => Some("Diamond"),
            Self::Pearl => Some("Pearl"),
            Self::Platinum => Some("Platinum"),
            Self::HeartGold => Some("HeartGold"),
            Self::SoulSilver => Some("SoulSilver"),
            Self::BattleRevolution => Some("BattleRevolution"),
            Self::Black => Some("Black"),
            Self::White => Some("White"),
            Self::Black2 => Some("Black2"),
            Self::White2 => Some("White2"),
            Self::X => Some("X"),
            Self::Y => Some("Y"),
            Self::OmegaRuby => Some("OmegaRuby"),
            Self::AlphaSapphire => Some("AlphaSapphire"),
            Self::Go => Some("GO"),
            Self::Sun => Some("Sun"),
            Self::Moon => Some("Moon"),
            Self::UltraSun => Some("UltraSun"),
            Self::UltraMoon => Some("UltraMoon"),
            Self::LetsGoPikachu => Some("LetsGoPikachu"),
            Self::LetsGoEevee => Some("LetsGoEevee"),
            Self::Sword => Some("Sword"),
            Self::Shield => Some("Shield"),
            Self::Home => Some("Home"),
            Self::LegendsArceus => Some("LegendsArceus"),
            Self::BrilliantDiamond => Some("BrilliantDiamond"),
            Self::ShiningPearl => Some("ShiningPearl"),
            Self::Scarlet => Some("Scarlet"),
            Self::Violet => Some("Violet"),
            Self::LegendsZa => Some("LegendsZa"),
            _ => None,
        }
    }

    pub fn logo_path(&self) -> Option<String> {
        self.logo().map(|filename| format!("/logos/{filename}.png"))
    }

    // source: https://bulbapedia.bulbagarden.net/wiki/Help:Color_templates
    pub const fn color(&self) -> &'static str {
        match *self {
            Self::Red => "#DA3914",
            Self::BlueGreen | Self::BlueJpn => "#2E50D8",
            Self::Yellow => "#FFD733",
            Self::Gold => "#DAA520",
            Self::Silver => "#C0C0C0",
            Self::Crystal => "#3D51A7",
            Self::Ruby => "#CD2236",
            Self::Sapphire => "#3D51A7",
            Self::Emerald => "#50C878",
            Self::FireRed | Self::FireRedSwitch => "#F15C01",
            Self::LeafGreen | Self::LeafGreenSwitch => "#9FDC00",
            Self::ColosseumXd => "#604E82",
            Self::Diamond => "#90BEED",
            Self::Pearl => "#DD7CB1",
            Self::Platinum => "#A0A08D",
            Self::HeartGold => "#E8B502",
            Self::SoulSilver => "#AAB9CF",
            Self::BattleRevolution => "#DCA202",
            Self::Black => "#444444",
            Self::White => "#E1E1E1",
            Self::Black2 => "#303E51",
            Self::White2 => "#EBC5C3",
            Self::X => "#025DA6",
            Self::Y => "#EA1A3E",
            Self::OmegaRuby => "#AB2813",
            Self::AlphaSapphire => "#26649C",
            Self::Go => "#66C49F",
            Self::Sun => "#F1912B",
            Self::Moon => "#5599CA",
            Self::UltraSun => "#E95B2B",
            Self::UltraMoon => "#226DB5",
            Self::LetsGoPikachu => "#F5DA26",
            Self::LetsGoEevee => "#D4924B",
            Self::Sword => "#006998",
            Self::Shield => "#7C0033",
            Self::Home => "#009F7A",
            Self::LegendsArceus => "#36597B",
            Self::BrilliantDiamond => "#44BAE5",
            Self::ShiningPearl => "#DA7D99",
            Self::Scarlet => "#F34134",
            Self::Violet => "#8334B7",
            Self::LegendsZa => "#31CA56",
            _ => "#666666",
        }
    }

    pub const fn all_valid() -> [OriginGame; 43] {
        [
            Self::Sapphire,
            Self::Ruby,
            Self::Emerald,
            Self::FireRed,
            Self::LeafGreen,
            Self::HeartGold,
            Self::SoulSilver,
            Self::Diamond,
            Self::Pearl,
            Self::Platinum,
            Self::ColosseumXd,
            Self::White,
            Self::Black,
            Self::White2,
            Self::Black2,
            Self::X,
            Self::Y,
            Self::AlphaSapphire,
            Self::OmegaRuby,
            Self::Sun,
            Self::Moon,
            Self::UltraSun,
            Self::UltraMoon,
            Self::Go,
            Self::Red,
            Self::BlueGreen,
            Self::BlueJpn,
            Self::Yellow,
            Self::Gold,
            Self::Silver,
            Self::Crystal,
            Self::LetsGoPikachu,
            Self::LetsGoEevee,
            Self::Sword,
            Self::Shield,
            Self::LegendsArceus,
            Self::BrilliantDiamond,
            Self::ShiningPearl,
            Self::Scarlet,
            Self::Violet,
            Self::LegendsZa,
            Self::FireRedSwitch,
            Self::LeafGreenSwitch,
        ]
    }

    pub fn is_gameboy(self) -> bool {
        (self >= Self::Red && self <= Self::Crystal) || self == Self::PolishedCrystal
    }

    pub fn is_gba(self) -> bool {
        self <= Self::LeafGreen || self == Self::FireRedSwitch || self == Self::LeafGreenSwitch
    }

    pub fn is_ds(self) -> bool {
        (self >= Self::HeartGold && self <= Self::Platinum)
            || (self >= Self::White && self <= Self::Black2)
    }

    pub fn is_3ds(self) -> bool {
        self >= Self::X && self <= Self::UltraMoon
    }

    pub const fn is_oras(self) -> bool {
        matches!(self, Self::OmegaRuby | Self::AlphaSapphire)
    }

    pub fn is_sm_usum(self) -> bool {
        self >= Self::Sun && self <= Self::UltraMoon
    }

    pub const fn is_lets_go(self) -> bool {
        matches!(self, Self::LetsGoEevee | Self::LetsGoPikachu)
    }

    pub const fn is_swsh(self) -> bool {
        matches!(self, Self::Sword | Self::Shield)
    }

    pub const fn is_bdsp(self) -> bool {
        matches!(self, Self::BrilliantDiamond | Self::ShiningPearl)
    }

    pub const fn is_scarlet_violet(self) -> bool {
        matches!(self, Self::Scarlet | Self::Violet)
    }

    pub const fn is_frlg_switch(self) -> bool {
        matches!(self, Self::FireRedSwitch | Self::LeafGreenSwitch)
    }

    pub fn is_origin_string(v: &str) -> bool {
        OriginGame::from_str(v).is_ok()
    }
}

impl From<u8> for OriginGame {
    fn from(value: u8) -> Self {
        match value {
            0 => OriginGame::Invalid0,
            1 => OriginGame::Sapphire,
            2 => OriginGame::Ruby,
            3 => OriginGame::Emerald,
            4 => OriginGame::FireRed,
            5 => OriginGame::LeafGreen,
            6 => OriginGame::Invalid6,
            7 => OriginGame::HeartGold,
            8 => OriginGame::SoulSilver,
            9 => OriginGame::Invalid9,
            10 => OriginGame::Diamond,
            11 => OriginGame::Pearl,
            12 => OriginGame::Platinum,
            13 => OriginGame::Invalid13,
            14 => OriginGame::Invalid14,
            15 => OriginGame::ColosseumXd,
            16 => OriginGame::BattleRevolution,
            17 => OriginGame::Invalid17,
            18 => OriginGame::Invalid18,
            19 => OriginGame::Invalid19,
            20 => OriginGame::White,
            21 => OriginGame::Black,
            22 => OriginGame::White2,
            23 => OriginGame::Black2,
            24 => OriginGame::X,
            25 => OriginGame::Y,
            26 => OriginGame::AlphaSapphire,
            27 => OriginGame::OmegaRuby,
            28 => OriginGame::Invalid28,
            29 => OriginGame::Invalid29,
            30 => OriginGame::Sun,
            31 => OriginGame::Moon,
            32 => OriginGame::UltraSun,
            33 => OriginGame::UltraMoon,
            34 => OriginGame::Go,
            35 => OriginGame::Red,
            36 => OriginGame::BlueGreen,
            37 => OriginGame::BlueJpn,
            38 => OriginGame::Yellow,
            39 => OriginGame::Gold,
            40 => OriginGame::Silver,
            41 => OriginGame::Crystal,
            42 => OriginGame::LetsGoPikachu,
            43 => OriginGame::LetsGoEevee,
            44 => OriginGame::Sword,
            45 => OriginGame::Shield,
            46 => OriginGame::Home,
            47 => OriginGame::LegendsArceus,
            48 => OriginGame::BrilliantDiamond,
            49 => OriginGame::ShiningPearl,
            50 => OriginGame::Scarlet,
            51 => OriginGame::Violet,
            52 => OriginGame::LegendsZa,
            53 => OriginGame::Invalid53,
            54 => OriginGame::Invalid54,
            55 => OriginGame::Invalid55,
            56 => OriginGame::FireRedSwitch,
            57 => OriginGame::LeafGreenSwitch,
            58 => OriginGame::PolishedCrystal,
            _ => OriginGame::Invalid0,
        }
    }
}

impl std::fmt::Display for OriginGame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.game_name_full())
    }
}

impl From<arbitrary_int::u4> for OriginGame {
    fn from(value: arbitrary_int::u4) -> Self {
        OriginGame::from(value.value())
    }
}

impl AsRef<str> for OriginGame {
    fn as_ref(&self) -> &str {
        self.game_name_full()
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct OriginGames;

#[cfg(feature = "wasm")]
pub static CHAMPIONS_COLOR: &str = "#E4332D";

#[wasm_bindgen]
#[allow(clippy::missing_const_for_fn)]
#[cfg(feature = "wasm")]
impl OriginGames {
    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "gameNameFull"))]
    pub fn game_name_full(value: u8) -> String {
        OriginGame::from(value).game_name_full().to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "gameNameShort"))]
    pub fn game_name_short(value: u8) -> String {
        OriginGame::from(value).game_name_short().to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen)]
    pub fn generation(value: u8) -> Generation {
        OriginGame::from(value).generation()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "gameSetting"))]
    pub fn game_setting(value: u8) -> Option<GameSetting> {
        OriginGame::from(value).game_setting()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "gameSettingName"))]
    pub fn game_setting_name(value: u8) -> Option<String> {
        OriginGame::from(value)
            .game_setting()
            .map(|r| r.to_string())
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "gamecubeIndex"))]
    pub fn gamecube_index(value: u8) -> Option<u8> {
        OriginGame::from(value).gamecube_index()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "markPath"))]
    pub fn mark_path(value: u8) -> Option<String> {
        OriginGame::from(value)
            .mark()
            .as_ref()
            .map(OriginMark::to_string)
            .map(|filename| format!("/origin_marks/{filename}.png"))
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen)]
    pub fn color(value: u8) -> String {
        OriginGame::from(value).color().to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "pluginColor"))]
    pub fn plugin_color_js(plugin_identifier: &str) -> String {
        plugin_color(plugin_identifier).to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "championsColor"))]
    pub fn champions_color_js() -> String {
        CHAMPIONS_COLOR.to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "logoPath"))]
    pub fn logo_path(value: u8) -> Option<String> {
        OriginGame::from(value)
            .logo()
            .map(|filename| format!("/logos/{filename}.png"))
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "championsLogoPath"))]
    pub fn champions_logo_path() -> String {
        "/logos/Champions.png".to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "getMetadata"))]
    pub fn get_metadata(value: u8) -> OriginGameWithData {
        OriginGameWithData::new(OriginGame::from(value))
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "allMetadata"))]
    pub fn all_metadata() -> Vec<OriginGameWithData> {
        OriginGame::all_valid()
            .map(OriginGameWithData::new)
            .to_vec()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "isGameboy"))]
    pub fn is_gameboy(value: u8) -> bool {
        OriginGame::from(value).is_gameboy()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "isGba"))]
    pub fn is_gba(value: u8) -> bool {
        OriginGame::from(value).is_gba()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "isOras"))]
    pub fn is_oras(value: u8) -> bool {
        OriginGame::from(value).is_oras()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "isLetsGo"))]
    pub fn is_lets_go(value: u8) -> bool {
        OriginGame::from(value).is_lets_go()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "isBdsp"))]
    pub fn is_bdsp(value: u8) -> bool {
        OriginGame::from(value).is_bdsp()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "isSwSh"))]
    pub fn is_swsh(value: u8) -> bool {
        OriginGame::from(value).is_swsh()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "isScarletViolet"))]
    pub fn is_scarlet_violet(value: u8) -> bool {
        OriginGame::from(value).is_scarlet_violet()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "isFrlgSwitch"))]
    pub fn is_frlg_switch(value: u8) -> bool {
        OriginGame::from(value).is_frlg_switch()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "isOriginGameString"))]
    pub fn is_origin_string(s: &str) -> bool {
        OriginGame::is_origin_string(s)
    }
}

pub fn plugin_color(plugin_identifier: &str) -> &'static str {
    match plugin_identifier {
        "unbound" => "#C127FE",
        "radical_red" => "#660000",
        "luminescent_platinum" => "#25C2A0",
        "compass" => "#FDF351",
        "polished_crystal" => "#0088FF",
        _ => "#666666",
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Serialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Generation {
    None,
    G1,
    G2,
    G3,
    G4,
    G5,
    G6,
    G7,
    G8,
    G9,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, EnumString, Display, Serialize, Clone, Copy, PartialEq, Eq)]
pub enum GameSetting {
    Kanto,
    Johto,
    Hoenn,
    Sinnoh,
    Unova,
    Kalos,
    Alola,
    Galar,
    Hisui,
    Paldea,

    Orre,
    PokemonGo,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Clone)]
#[cfg(feature = "wasm")]
pub struct OriginGameWithData {
    origin: OriginGame,
    name: String,
    mark: Option<OriginMark>,
    generation: Generation,
}

#[cfg(feature = "wasm")]
impl OriginGameWithData {
    pub fn new(origin: OriginGame) -> Self {
        Self {
            origin,
            name: origin.game_name_full().to_owned(),
            mark: origin.mark(),
            generation: origin.generation(),
        }
    }
}

#[wasm_bindgen]
#[allow(clippy::missing_const_for_fn)]
#[cfg(feature = "wasm")]
impl OriginGameWithData {
    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn game(&self) -> OriginGame {
        self.origin
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn name(&self) -> String {
        self.name.to_string()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn mark(&self) -> Option<String> {
        self.mark.map(|m| m.to_string())
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn generation(&self) -> Generation {
        self.generation
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, PartialEq, Eq, Clone, Copy, strum::EnumString, strum::IntoStaticStr)]
pub enum OriginMark {
    GameBoy,
    GameBoyAdvance,
    GameCube,
    NintendoDs,
    NintendoDsi,
    Pentagon,
    Alola,
    LetsGo,
    Galar,
    Hisui,
    Bdsp,
    Tera,
    Mega,
    Go,
}

impl std::fmt::Display for OriginMark {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.into())
    }
}
