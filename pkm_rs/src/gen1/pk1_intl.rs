use pkm_rs_resources::items::{Item, ItemGen1};
use pkm_rs_types::{Dvs, NationalDex, PkmType, StatsPreSplit};
use wasm_bindgen::prelude::*;

use crate::gen1::pk1_buffer::Pk1IntlBoxBuffer;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct Pk1Intl {
    pub species_index: SpeciesGen1,
    pub current_hp: u16,
    pub level_stored: u8,
    pub status_condition: u8,
    pub type1: PkmType,
    pub type2: PkmType,
    pub held_item: Option<ItemGen1>,
    pub moves: [u8; 4],
    pub trainer_id: u16,
    pub exp: u32,
    pub evs: StatsPreSplit,
    pub dvs: Dvs,
    pub move_pp_data: [u8; 4],
}

impl TryFrom<Pk1IntlBoxBuffer> for Pk1Intl {
    type Error = crate::result::Error;

    fn try_from(value: Pk1IntlBoxBuffer) -> Result<Self, Self::Error> {
        Ok(Self {
            national_dex: value.species_index.into_ndex()?,
            current_hp: value.current_hp.get(),
            held_item: value
                .held_item
                .map(ItemGen1::from_nonzero)
                .and_then(|g1| g1.to_modern()),
            // moves: MoveSlots::from_arrays(value.moves, pp, pp_ups),
            trainer_id: value.trainer_id.get(),
            exp: value.exp(),
            evs: value.evs(),
            dvs: value.dvs(),
        })
    }
}
