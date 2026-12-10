use super::gen1_pokemon_index::SpeciesGen1;
use crate::strings::Gen1StringIntl;
use crate::traits::IsShiny;
use crate::{gen1::pk1_buffer::Pk1IntlFile, traits::HasSpeciesAndForm};

use pkm_rs_resources::species::{BaseForm, FormMetadata, GetSpeciesMetadata};
use pkm_rs_resources::{items::ItemGen1, moves::MoveSlots, species::SpeciesMetadata};
use pkm_rs_types::{Dvs, NationalDex, PkmType, StatsPreSplit};

use serde::Serialize;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Debug, Clone, Copy, Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct Pk1Intl {
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub national_dex: NationalDex,
    pub current_hp: u16,
    pub level_stored: u8,
    pub status_condition: u8,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub type1: PkmType,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub type2: PkmType,
    pub held_item_index: Option<ItemGen1>,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub moves: MoveSlots,
    pub trainer_id: u16,
    pub exp: u32,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub evs: StatsPreSplit,
    pub dvs: Dvs,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub nickname: Gen1StringIntl,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub trainer_name: Gen1StringIntl,
}

impl Pk1Intl {
    fn calculate_level(&self) -> u8 {
        self.get_species_metadata()
            .experience_growth
            .calculate_level(self.exp)
    }
}

impl HasSpeciesAndForm for Pk1Intl {
    fn get_species_metadata(&self) -> &'static SpeciesMetadata {
        self.national_dex.get_species_metadata()
    }

    fn get_form_metadata(&self) -> &'static FormMetadata {
        self.national_dex.base_form().get_form_metadata()
    }

    fn calculate_level(&self) -> u8 {
        self.get_species_metadata()
            .experience_growth
            .calculate_level(self.exp)
    }
}

impl IsShiny for Pk1Intl {
    fn is_shiny(&self) -> bool {
        self.dvs.shiny()
    }

    fn is_square_shiny(&self) -> bool {
        false
    }
}

impl TryFrom<&Pk1IntlFile> for Pk1Intl {
    type Error = crate::result::Error;

    fn try_from(value: &Pk1IntlFile) -> Result<Self, Self::Error> {
        Ok(Self {
            national_dex: value.box_data.species_index.into_ndex()?,
            current_hp: value.box_data.current_hp.get(),
            level_stored: value.box_data.level_stored,
            status_condition: value.box_data.status_condition,
            type1: PkmType::from_byte_gen12(value.box_data.type1.0).unwrap_or_default(),
            type2: PkmType::from_byte_gen12(value.box_data.type2.0).unwrap_or_default(),
            held_item_index: value.box_data.held_item.map(ItemGen1::from_nonzero),
            moves: value.box_data.move_slots(),
            trainer_id: value.box_data.trainer_id.get(),
            exp: value.box_data.exp(),
            evs: value.box_data.evs(),
            dvs: value.box_data.dvs(),
            nickname: value.nickname,
            trainer_name: value.trainer_name,
        })
    }
}

#[cfg(test)]
impl crate::tests::PkhexJson for Pk1Intl {
    fn to_pkhex_json_value(&self) -> std::result::Result<serde_json::Value, serde_json::Error> {
        let mut value = serde_json::to_value(self)?;
        value["nickname_trash"] = serde_json::json!(
            self.nickname
                .bytes()
                .iter()
                .map(|b| format!("{:02X}", b))
                .collect::<String>()
        );

        value["level"] = serde_json::json!(self.calculate_level());

        Ok(value)
    }
}
