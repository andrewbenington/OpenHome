use crate::gen1::gen1_save::Gen1SaveIntl;
use crate::gen1::pk1_buffer::Pk1IntlFile;
use crate::result::{Error, Result};
use crate::traits::{HasSpeciesAndForm, IsShiny};
#[cfg(feature = "wasm")]
use pkm_rs_types::{BinaryGender, Gender};
use pkm_rs_types::{JsResult, Language, OriginGame, StatsPreSplit, TryIntoTs, TsResult};
use wasm_bindgen::prelude::*;
use zerocopy::FromBytes;

use crate::convert_strategy::ConvertStrategy;
use crate::gen1::{
    BOX_COLS_INTL, BOX_COUNT_INTL, BOX_ROWS_INTL, BOX_SLOTS_INTL, Pk1Intl, Pk1SaveFileData,
};

use serde::{Deserialize, Serialize};
use tsify::{Ts, Tsify};

use crate::ohpkm::{OhpkmConvert, OhpkmV2};

#[derive(Debug, Clone, Copy, Tsify, Serialize, Deserialize)]
pub struct Gen1SaveFileDataWasm {
    game: Option<OriginGame>,
    language: Language,
    pikachu_friendship: u8,
    is_trainers_starter_pikachu: bool,
}

impl Pk1SaveFileData for Gen1SaveFileDataWasm {
    fn game(&self) -> Option<OriginGame> {
        self.game
    }

    fn language(&self) -> Language {
        self.language
    }

    fn pikachu_friendship(&self) -> u8 {
        self.pikachu_friendship
    }

    fn is_trainers_starter_pikachu(&self, _mon: &Pk1IntlFile) -> bool {
        self.is_trainers_starter_pikachu
    }
}

#[wasm_bindgen(js_class = Pk1IntlWasm)]
#[allow(clippy::missing_const_for_fn)]
impl Pk1Intl {
    #[wasm_bindgen(js_name = fromOhpkmBytes)]
    pub fn from_ohpkm_bytes(bytes: Vec<u8>, strategy: Ts<ConvertStrategy>) -> JsResult<Self> {
        let ohpkm = OhpkmV2::from_bytes(&bytes)?;
        Ok(Self::from_ohpkm(&ohpkm, strategy.to_rust()?)?)
    }

    #[wasm_bindgen(js_name = fromPk1FileBytes)]
    pub fn from_pk1_file_bytes_wasm(
        bytes: Box<[u8]>,
        save_data: Option<Ts<Gen1SaveFileDataWasm>>,
    ) -> Result<Self> {
        let save_data = save_data.map(|data| data.to_rust()).transpose()?;
        Self::from_file_bytes_and_save(&bytes, save_data.as_ref())
    }

    #[wasm_bindgen(js_name = toPk1FileBytes)]
    pub fn to_pk1_file_bytes_wasm(&self) -> Result<Vec<u8>> {
        self.to_file_bytes().map(|b| b.to_vec())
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

    #[wasm_bindgen(getter = isFatefulEncounter)]
    pub fn is_fateful_encounter_wasm(&self) -> bool {
        use pkm_rs_resources::species::BaseForm;

        self.national_dex
            .base_form()
            .get_form_metadata()
            .is_mythical
    }

    #[wasm_bindgen(getter = gender)]
    pub fn gender_wasm(&self) -> Gender {
        self.gen2_gender_from_dvs()
    }

    #[wasm_bindgen(getter = nickname)]
    pub fn nickname_wasm(&self) -> String {
        self.nickname.to_string_lossy()
    }

    #[wasm_bindgen(setter = nickname)]
    pub fn set_nickname_wasm(&mut self, v: String) {
        use crate::strings::Gen1StringIntl;

        self.nickname = Gen1StringIntl::from_string(v);
    }

    #[wasm_bindgen(getter = trainerName)]
    pub fn trainer_name_wasm(&self) -> String {
        self.trainer_name.to_string_lossy()
    }

    #[wasm_bindgen(setter = trainerName)]
    pub fn set_trainer_name_wasm(&mut self, v: String) {
        use crate::strings::Gen1StringIntl;

        self.nickname = Gen1StringIntl::from_string(v);
    }

    #[wasm_bindgen(getter = trainerGender)]
    pub fn trainer_gender_wasm(&self) -> BinaryGender {
        BinaryGender::Male
    }

    #[wasm_bindgen(getter = heldItemIndex)]
    pub fn held_item_index_wasm(&self) -> Option<u16> {
        self.modern_held_item().map(|item| item.get())
    }

    #[wasm_bindgen(getter = heldItemName)]
    pub fn held_item_name_wasm(&self) -> Option<String> {
        self.held_item_index.map(|item| item.get_metadata().name())
    }

    #[wasm_bindgen(getter = isNicknamed)]
    pub fn is_nicknamed_wasm(&self) -> bool {
        self.is_nicknamed()
    }

    #[wasm_bindgen(js_name = toOhpkm)]
    pub fn to_ohpkm_wasm(&self) -> Result<OhpkmV2> {
        OhpkmV2::convert_with_backup(self, self.to_file_bytes()?.as_ref())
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

#[wasm_bindgen(js_class = Gen1SaveIntlRust)]
#[allow(clippy::missing_const_for_fn)]
impl Gen1SaveIntl {
    #[wasm_bindgen(js_name = getMonAt)]
    pub fn get_mon_at_wasm(&self, box_index: u8, box_slot: u8) -> Result<Option<Pk1Intl>> {
        self.get_mon_at(
            box_index.try_into().or(Err(Error::BoxIndex(box_index)))?,
            box_slot.try_into().or(Err(Error::BoxSlot(box_index)))?,
        )
    }

    // #[wasm_bindgen(js_name = setMonAt)]
    // pub fn set_mon_at_wasm(&mut self, box_index: u8, box_slot: u8, mon: Option<Pk7>) {
    //     if let Ok(box_index) = box_index.try_into()
    //         && let Ok(box_slot) = box_slot.try_into()
    //     {
    //         self.set_mon_at(box_index, box_slot, mon)
    //     }
    // }

    #[wasm_bindgen(js_name = fromBytes)]
    pub fn from_bytes_wasm(
        bytes: Box<[u8]>,
        game: Option<OriginGame>,
        language: Language,
    ) -> Result<Self> {
        Self::from_bytes(&bytes, game, language)
    }

    #[wasm_bindgen(js_name = isValidSave)]
    pub fn is_valid_save_wasm(bytes: &[u8]) -> bool {
        Self::is_save(bytes)
    }

    #[wasm_bindgen(getter = displayId)]
    pub fn display_tid_wasm(&self) -> String {
        self.display_tid()
    }

    //pub fn trainer_name_wasm(&self) -> String

    #[wasm_bindgen(getter = trainerId)]
    pub fn trainer_id_wasm(&self) -> u16 {
        self.trainer_id()
    }

    #[wasm_bindgen(getter = trainerGender)]
    pub fn trainer_gender_wasm(&self) -> u16 {
        self.trainer_gender() as u16
    }

    #[wasm_bindgen(getter = MAX_BOX_COUNT)]
    pub fn max_box_count_wasm() -> u8 {
        BOX_COUNT_INTL
    }

    #[wasm_bindgen(getter = BOX_ROWS)]
    pub fn box_rows_wasm() -> u8 {
        BOX_ROWS_INTL
    }

    #[wasm_bindgen(getter = BOX_COLS)]
    pub fn box_cols_wasm() -> u8 {
        BOX_COLS_INTL
    }

    #[wasm_bindgen(getter = SLOTS_PER_BOX)]
    pub fn box_size() -> u8 {
        BOX_SLOTS_INTL
    }

    #[wasm_bindgen(getter = currentPcBoxIdx)]
    pub fn current_pc_box_idx_wasm(&self) -> u8 {
        self.current_box_index_raw()
    }

    #[wasm_bindgen(getter = isYellow)]
    pub fn is_yellow_wasm(&self) -> bool {
        self.has_yellow_data()
    }

    #[wasm_bindgen(js_name = includesOrigin)]
    pub fn includes_origin_wasm(origin: OriginGame) -> bool {
        Self::includes_origin(origin)
    }

    #[wasm_bindgen(js_name = fileIsSave)]
    pub fn file_is_save_wasm(bytes: &[u8]) -> bool {
        Self::is_save(bytes)
    }
}
