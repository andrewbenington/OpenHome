use super::gen1_pokemon_index::SpeciesGen1;
use crate::gen1::pk1_buffer::Pk1IntlBoxBuffer;

use pkm_rs_resources::{
    items::{Item, ItemGen1},
    moves::MoveSlots,
    species::SpeciesForm,
};
use pkm_rs_types::{Dvs, NationalDex, PkmType, StatsPreSplit};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct Pk1Intl {
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub species_index: SpeciesGen1,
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
}

impl TryFrom<Pk1IntlBoxBuffer> for Pk1Intl {
    type Error = crate::result::Error;

    fn try_from(value: Pk1IntlBoxBuffer) -> Result<Self, Self::Error> {
        Ok(Self {
            species_index: value.species_index,
            current_hp: value.current_hp.get(),
            level_stored: value.level_stored,
            status_condition: value.status_condition,
            type1: PkmType::from_byte_gen12(value.type1.0).expect(""),
            type2: PkmType::from_byte_gen12(value.type2.0).expect(""),
            held_item_index: value.held_item.map(ItemGen1::from_nonzero),
            moves: value.move_slots(),
            trainer_id: value.trainer_id.get(),
            exp: value.exp(),
            evs: value.evs(),
            dvs: value.dvs(),
        })
    }
}
