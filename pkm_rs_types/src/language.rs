use std::str::FromStr;

use serde::{Deserialize, Serialize};

use strum::IntoEnumIterator;
use strum_macros::Display;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

use crate::{Error, Generation, OriginGame, Result};

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;

pub const LANGUAGE_MAX: u8 = Language::SpanishLatinAmerica as u8;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(
    Debug,
    Default,
    Serialize,
    Deserialize,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Display,
    strum::EnumString,
    strum::EnumIter,
    zerocopy::TryFromBytes,
    zerocopy::Unaligned,
    zerocopy::KnownLayout,
    zerocopy::IntoBytes,
    zerocopy::Immutable,
)]
#[repr(u8)]
pub enum Language {
    #[default]
    None,
    Japanese,
    English,
    French,
    Italian,
    German,
    UNUSED,
    SpanishSpain,
    Korean,
    ChineseSimplified,
    ChineseTraditional,
    SpanishLatinAmerica,
}

impl Language {
    pub const fn as_abbr(&self) -> &'static str {
        match self {
            Language::None => "NONE",
            Language::Japanese => "JPN",
            Language::English => "ENG",
            Language::French => "FRA",
            Language::Italian => "ITA",
            Language::German => "DEU",
            Language::UNUSED => "--",
            Language::SpanishSpain => "ES-ES",
            Language::Korean => "KOR",
            Language::ChineseSimplified => "CHS",
            Language::ChineseTraditional => "CHT",
            Language::SpanishLatinAmerica => "ES-LA",
        }
    }

    pub const fn as_full_str(&self) -> &'static str {
        match self {
            Language::None => "(none)",
            Language::Japanese => "日本語",
            Language::English => "English",
            Language::French => "Français",
            Language::Italian => "Italiano",
            Language::German => "Deutsch",
            Language::UNUSED => "--",
            Language::SpanishSpain => "Español (España)",
            Language::Korean => "한국어",
            Language::ChineseSimplified => "简体中文",
            Language::ChineseTraditional => "繁體中文",
            Language::SpanishLatinAmerica => "Español (Latinoamérica)",
        }
    }

    pub const fn try_from_gcn(value: u8) -> Result<Self> {
        match value {
            0 => Ok(Language::None),
            1 => Ok(Language::Japanese),
            2 => Ok(Language::English),
            3 => Ok(Language::German),
            4 => Ok(Language::French),
            5 => Ok(Language::Italian),
            6 => Ok(Language::SpanishSpain),
            _ => Err(Error::LanguageIndex {
                language_index: value,
            }),
        }
    }

    pub const fn egg_name(&self) -> &'static str {
        match self {
            Language::None => "",
            Language::Japanese => "タマゴ",
            Language::English => "Egg",
            Language::French => "Œuf",
            Language::Italian => "Uovo",
            Language::German => "Ei",
            Language::UNUSED => "",
            Language::SpanishSpain => "Huevo",
            Language::Korean => "알",
            Language::ChineseSimplified => "蛋",
            Language::ChineseTraditional => "蛋",
            Language::SpanishLatinAmerica => "Huevo",
        }
    }

    pub fn translation_exists_for(&self, game: OriginGame) -> bool {
        match self {
            Language::None => false,
            Language::Japanese
            | Language::English
            | Language::French
            | Language::Italian
            | Language::German
            | Language::SpanishSpain => true,
            Language::UNUSED => false,
            Language::Korean => game.generation() != Generation::G1,
            Language::ChineseSimplified | Language::ChineseTraditional => {
                game.generation() >= Generation::G7
            }
            Language::SpanishLatinAmerica => game >= OriginGame::LegendsZa,
        }
    }
}

impl TryFrom<u8> for Language {
    type Error = Error;

    fn try_from(value: u8) -> Result<Self> {
        match value {
            0 => Ok(Language::None),
            1 => Ok(Language::Japanese),
            2 => Ok(Language::English),
            3 => Ok(Language::French),
            4 => Ok(Language::Italian),
            5 => Ok(Language::German),
            6 => Ok(Language::UNUSED),
            7 => Ok(Language::SpanishSpain),
            8 => Ok(Language::Korean),
            9 => Ok(Language::ChineseSimplified),
            10 => Ok(Language::ChineseTraditional),
            11 => Ok(Language::SpanishLatinAmerica),
            _ => Err(Error::LanguageIndex {
                language_index: value,
            }),
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct Languages;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[allow(clippy::missing_const_for_fn)]
impl Languages {
    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "all"))]
    pub fn all_wasm() -> Vec<Language> {
        Language::iter().collect()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "fromByteOrNone"))]
    pub fn from_u8_or_none(value: u8) -> Language {
        Language::try_from(value).unwrap_or(Language::None)
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "fromByteOrNoneGcn"))]
    pub fn from_u8_or_none_gcn(value: u8) -> Language {
        Language::try_from_gcn(value).unwrap_or(Language::None)
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "fromStringOrNone"))]
    pub fn from_string_or_none(value: &str) -> Option<Language> {
        Language::from_str(value).ok()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "abbreviationFromByte"))]
    pub fn abbreviation_from_byte(value: u8) -> String {
        Languages::from_u8_or_none(value).as_abbr().to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "displayFromByte"))]
    pub fn display_from_byte(value: u8) -> String {
        Languages::from_u8_or_none(value).as_full_str().to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "abbreviationFromByteGcn"))]
    pub fn abbreviation_from_byte_gcn(value: u8) -> String {
        Languages::from_u8_or_none_gcn(value).as_abbr().to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "toGcnByte"))]
    pub fn to_gcn_byte(value: u8) -> u8 {
        match Language::try_from(value).unwrap_or(Language::None) {
            Language::None => 0,
            Language::Japanese => 1,
            Language::English => 2,
            Language::German => 3,
            Language::French => 4,
            Language::Italian => 5,
            Language::SpanishSpain => 6,
            _ => 0,
        }
    }
}
