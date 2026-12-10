use crate::gen1::pk1_buffer::Pk1IntlFile;
use crate::result::{Result, StdResult};
use crate::traits::{HasSpeciesAndForm, IsShiny};
use pkm_rs_resources::items::{Item, ItemGen1};
use pkm_rs_types::{Dvs, JsResult, NationalDex, StatsPreSplit, TryIntoTs, TsResult};
use wasm_bindgen::prelude::*;
use zerocopy::FromBytes;

use crate::convert_strategy::ConvertStrategy;
use crate::gen1::{Pk1Intl, pk1_buffer::Pk1IntlBoxBuffer};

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

    fn try_from(value: Pk1IntlBoxBuffer) -> StdResult<Self, Self::Error> {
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

use tsify::Ts;
use wasm_bindgen::prelude::*;

use crate::ohpkm::{OhpkmConvert, OhpkmV2};
use pkm_rs_resources::abilities::AbilityIndexWasm;

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_class = Pk6Wasm)]
#[allow(clippy::missing_const_for_fn)]
impl Pk1Intl {
    #[wasm_bindgen(js_name = fromOhpkmBytes)]
    pub fn from_ohpkm_bytes(bytes: Vec<u8>, strategy: Ts<ConvertStrategy>) -> JsResult<Self> {
        let ohpkm = OhpkmV2::from_bytes(&bytes)?;
        Ok(Self::from_ohpkm(&ohpkm, strategy.to_rust()?)?)
    }

    #[wasm_bindgen(js_name = fromPk1FileBytes)]
    pub fn from_pk1_file_bytes_wasm(bytes: Box<[u8]>) -> Result<Self> {
        Self::from_file_bytes(&bytes)
    }

    #[wasm_bindgen(getter)]
    pub fn move_indices(&self) -> Vec<u16> {
        self.moves.indices()
    }

    #[wasm_bindgen(setter)]
    pub fn set_move_indices(&mut self, value: &[u16]) {
        self.moves.set_indices(value);
    }

    #[wasm_bindgen(getter)]
    pub fn move_pp(&self) -> Vec<u8> {
        self.moves.pp()
    }

    #[wasm_bindgen(setter)]
    pub fn set_move_pp(&mut self, value: &[u8]) {
        self.moves.set_pp(value);
    }

    #[wasm_bindgen(getter)]
    pub fn move_pp_ups(&self) -> Vec<u8> {
        self.moves.pp_ups()
    }

    #[wasm_bindgen(setter)]
    pub fn set_move_pp_ups(&mut self, value: &[u8]) {
        self.moves.set_pp_ups(value);
    }

    #[wasm_bindgen(getter = nationalDex)]
    pub fn national_dex_wasm(&self) -> u16 {
        self.national_dex as u16
    }

    #[wasm_bindgen(getter = formIndex)]
    pub fn form_index_wasm(&self) -> u16 {
        0
    }

    #[wasm_bindgen(getter = evs)]
    pub fn evs_wasm(&self) -> TsResult<StatsPreSplit> {
        self.evs.try_into_ts()
    }

    #[wasm_bindgen(getter = ivs)]
    pub fn dvs_wasm(&self) -> TsResult<StatsPreSplit> {
        StatsPreSplit::from(self.dvs).try_into_ts()
    }

    #[wasm_bindgen(js_name = toOhpkm)]
    pub fn to_ohpkm(&self) -> Result<OhpkmV2> {
        OhpkmV2::convert_with_backup(self, &self.to_party_bytes())
    }

    #[wasm_bindgen(js_name = isEmptySlot)]
    pub fn is_empty_slot_wasm(bytes: Vec<u8>) -> bool {
        match Pk1IntlFile::ref_from_bytes(&bytes) {
            Ok(pk1_file_buffer) => pk1_file_buffer.box_data.is_empty_slot(),
            Err(_) => false,
        }
    }

    #[wasm_bindgen(js_name = calculateLevel)]
    pub fn calculate_level_wasm(&self) -> u8 {
        self.calculate_level()
    }

    #[wasm_bindgen(js_name = calculateStats)]
    pub fn calculate_stats_wasm(&self) -> TsResult<StatsPreSplit> {
        self.calculate_stats().try_into_ts()
    }

    #[wasm_bindgen(js_name = isShiny)]
    pub fn is_shiny_wasm(&self) -> bool {
        self.is_shiny()
    }

    #[wasm_bindgen(js_name = isSquareShiny)]
    pub fn is_square_shiny_wasm(&self) -> bool {
        self.is_square_shiny()
    }
}
