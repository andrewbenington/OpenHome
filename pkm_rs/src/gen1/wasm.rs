use pkm_rs_resources::items::{Item, ItemGen1};
use pkm_rs_types::{Dvs, NationalDex, StatsPreSplit};
use wasm_bindgen::prelude::*;

use crate::gen1::pk1_buffer::Pk1IntlBoxBuffer;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct Pk1IntlWasm {
    pub national_dex: NationalDex,
    pub current_hp: u16,
    pub held_item: Option<Item>,
    // #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    // pub moves: MoveSlots,
    pub trainer_id: u16,
    pub exp: u32,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub evs: StatsPreSplit,
    pub dvs: Dvs,
}

impl TryFrom<Pk1IntlBoxBuffer> for Pk1IntlWasm {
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
