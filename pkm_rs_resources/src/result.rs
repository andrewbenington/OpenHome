use pkm_rs_types::NationalDex;
use serde::{Serialize, Serializer};
use std::fmt::Display;

use crate::abilities::ABILITY_MAX;
use crate::items::ITEM_MAX;
use crate::moves::MoveConversionError;
use crate::natures::NATURE_MAX;
use crate::pkhex_text;
use crate::species::GetSpeciesMetadata;

#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    PkmRsTypes(pkm_rs_types::Error),
    #[error(
        "Invalid National Dex number {national_dex} (must be between 1 and {})",
        NationalDex::MAX
    )]
    NationalDex { national_dex: u16 },
    #[error( "Invalid form index {form_index} for Pokémon {} (must be <= {})",
                    pkhex_text::species_name_en(*national_dex),
                    national_dex.get_species_metadata().forms.len())]
    FormIndex {
        national_dex: NationalDex,
        form_index: u16,
    },
    #[error("Invalid nature index {nature_index} (must be between 1 and {NATURE_MAX})")]
    NatureIndex { nature_index: u8 },
    #[error("Invalid ability index {ability_index} (must be between 1 and {ABILITY_MAX})")]
    AbilityIndex { ability_index: u16 },
    #[error("Invalid ability index {item_index} (must be between 1 and {ITEM_MAX})")]
    ItemIndex { item_index: u16 },
    #[error(transparent)]
    MoveConvert(MoveConversionError),
    #[error("Invalid {} tera type value: {value}", format_is_override(*.is_override))]
    TeraType { value: u8, is_override: bool },
}

const fn format_is_override(is_override: bool) -> &'static str {
    match is_override {
        false => "original",
        true => "override",
    }
}

impl Serialize for Error {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl From<Error> for String {
    fn from(value: Error) -> Self {
        value.to_string()
    }
}

impl From<pkm_rs_types::Error> for Error {
    fn from(value: pkm_rs_types::Error) -> Self {
        Self::PkmRsTypes(value)
    }
}

pub type Result<T> = core::result::Result<T, Error>;
