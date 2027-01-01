use crate::convert_strategy::ConvertStrategy;
use crate::gen1::gen1_save_intl::Gen1SaveIntl;
use crate::gen1::gen1_save_jp::Gen1SaveJp;
use crate::gen1::pk1_stored::Pk1File;
use crate::gen1::{
    BOX_COLS_INTL, BOX_COLS_JP, BOX_COUNT_INTL_U8, BOX_COUNT_JP_U8, BOX_ROWS_INTL, BOX_ROWS_JP,
    BOX_SLOTS_INTL_U8, BOX_SLOTS_JP_U8, BoxIndex, Gen1SaveContext, Pk1Complete, STRING_LENGTH_INTL,
    STRING_LENGTH_JP,
};
use crate::ohpkm::{OhpkmConvert, OhpkmV2};
use crate::result::{Error, Result, StdResult};
use crate::traits::{HasSpeciesFormMetadata, IsShiny};

use pkm_rs_types::{
    BinaryGender, BoundViolated, Gender, JsResult, Language, OriginGame, StatsPreSplit, TryIntoTs,
    TsResult,
};
use serde::{Deserialize, Serialize};
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

#[derive(Debug, Clone, Copy, Tsify, Serialize, Deserialize)]
pub struct Gen1SaveFileDataWasm {
    game: Option<OriginGame>,
    language: Language,
    pikachu_friendship: u8,
    trainer_id: u16,
}

impl Gen1SaveContext for Gen1SaveFileDataWasm {
    fn game(&self) -> Option<OriginGame> {
        self.game
    }

    fn language(&self) -> Language {
        self.language
    }

    fn pikachu_friendship(&self) -> u8 {
        self.pikachu_friendship
    }

    fn trainer_id(&self) -> u16 {
        self.trainer_id
    }
}

#[wasm_bindgen(js_class = Pk1CompleteWasm)]
#[allow(clippy::missing_const_for_fn)]
impl Pk1Complete {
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
        match save_data.map(|data| data.to_rust()).transpose()? {
            Some(save) => Self::from_stored_bytes_and_save_nonempty(&bytes, &save),
            None => Self::from_stored_bytes_unknown_save_nonempty(&bytes),
        }
    }

    #[wasm_bindgen(js_name = toPk1FileBytes)]
    pub fn to_pk1_file_bytes_wasm(&self) -> Result<Vec<u8>> {
        self.to_file_bytes()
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

    #[wasm_bindgen(getter = dvs)]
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
        self.nickname_lossy()
    }

    #[wasm_bindgen(setter = nickname)]
    pub fn set_nickname_wasm(&mut self, v: String) {
        self.regional_data.set_nickname_lossy(&v);
    }

    #[wasm_bindgen(getter = trainerName)]
    pub fn trainer_name_wasm(&self) -> String {
        self.trainer_name_lossy()
    }

    #[wasm_bindgen(setter = trainerName)]
    pub fn set_trainer_name_wasm(&mut self, v: String) {
        self.regional_data.set_trainer_name_lossy(&v);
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

    #[wasm_bindgen(getter = language)]
    pub fn language_wasm(&self) -> Language {
        self.language()
    }

    #[wasm_bindgen(js_name = toOhpkm)]
    pub fn to_ohpkm_wasm(&self) -> Result<OhpkmV2> {
        OhpkmV2::convert_with_backup(self, &self.to_file_bytes()?)
    }

    #[wasm_bindgen(js_name = isEmptySlot)]
    pub fn is_empty_slot_wasm(bytes: Vec<u8>) -> bool {
        if let Ok(buffer) = Pk1File::<STRING_LENGTH_INTL>::ref_from_bytes(&bytes) {
            buffer.is_empty_slot()
        } else if let Ok(buffer) = Pk1File::<STRING_LENGTH_JP>::ref_from_bytes(&bytes) {
            buffer.is_empty_slot()
        } else {
            false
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
    pub fn get_mon_at_wasm(
        &self,
        box_index: usize,
        box_slot: usize,
    ) -> Result<Option<Pk1Complete>> {
        self.get_mon_at(
            box_index
                .try_into()
                .or(Err(Error::BoxIndex(box_index as u8)))?,
            box_slot
                .try_into()
                .or(Err(Error::BoxSlot(box_index as u8)))?,
        )
    }

    #[wasm_bindgen(js_name = setMonAt)]
    pub fn set_mon_at_wasm(
        &mut self,
        box_index: u8,
        box_slot: u8,
        mon: Option<Pk1Complete>,
    ) -> Result<()> {
        match mon {
            Some(mon) => {
                self.try_replace_mon_at_checked(box_index, box_slot, mon)?;

                Ok(())
            }
            None => self.remove_mon_at_checked(box_index, box_slot),
        }
    }

    #[wasm_bindgen(js_name = fromBytes)]
    pub fn from_bytes_wasm(
        bytes: Box<[u8]>,
        game_idx: Option<u8>,
        language_idx: Option<u8>,
    ) -> Result<Self> {
        Self::from_bytes(
            &bytes,
            game_idx.and_then(OriginGame::try_from_u8),
            language_idx
                .and_then(|idx| Language::try_from(idx).ok())
                .unwrap_or_default(),
        )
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
        BOX_COUNT_INTL_U8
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
        BOX_SLOTS_INTL_U8
    }

    #[wasm_bindgen(getter = currentPcBoxIdx)]
    pub fn current_pc_box_idx_wasm(&self) -> usize {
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

    #[wasm_bindgen(js_name = getBoxMonCount)]
    pub fn box_mon_count_wasm(&mut self, box_index: usize) -> std::result::Result<usize, JsError> {
        match BoxIndex::check_bound(box_index) {
            Ok(index) => Ok(self.box_mon_count(index)),
            Err(BoundViolated) => Err(BoundViolated.into()),
        }
    }

    #[wasm_bindgen(js_name = getPcMonCount)]
    pub fn pc_mon_count_wasm(&mut self) -> u16 {
        self.pc_mon_count() as u16
    }

    #[wasm_bindgen(js_name = convertOhpkm)]
    pub fn convert_ohpkm_wasm(
        &self,
        ohpkm: crate::ohpkm::OhpkmV2,
        strategy: Ts<crate::convert_strategy::ConvertStrategy>,
    ) -> Result<Pk1Complete> {
        self.convert_ohpkm(ohpkm, strategy.to_rust()?)
    }

    #[wasm_bindgen(getter = trainerName)]
    pub fn trainer_name_wasm(&self) -> String {
        self.trainer_name().to_string_lossy()
    }

    #[wasm_bindgen(js_name = getBoxName)]
    pub fn box_name_wasm(&mut self, box_index: usize) -> JsResult<String> {
        Ok(self.get_box_name(BoxIndex::check_bound(box_index)?))
    }

    #[wasm_bindgen(getter = gameOfOrigin)]
    pub fn origin_game_wasm(&self) -> OriginGame {
        self.game().unwrap_or(OriginGame::Red)
    }

    #[wasm_bindgen(setter = gameOfOrigin)]
    pub fn set_origin_game_wasm(&mut self, game: OriginGame) {
        self.game = Some(game);
    }

    #[wasm_bindgen(getter = language)]
    pub fn language_wasm(&self) -> Language {
        self.language()
    }

    #[wasm_bindgen(js_name = prepareBytesForSaving)]
    pub fn prepare_bytes_for_saving_wasm(&mut self) -> Box<[u8]> {
        self.prepare_for_saving();
        self.get_bytes_copied().into_boxed_slice()
    }

    #[wasm_bindgen(js_name = getDisplayData)]
    pub fn display_data(&self) -> StdResult<js_sys::Object, JsValue> {
        let obj = js_sys::Object::new();
        add_string(&obj, "Current Box", self.current_box_index_raw())?;

        Ok(obj)
    }
}

#[wasm_bindgen(js_class = Gen1SaveJpRust)]
#[allow(clippy::missing_const_for_fn)]
impl Gen1SaveJp {
    #[wasm_bindgen(js_name = getMonAt)]
    pub fn get_mon_at_wasm(
        &self,
        box_index: usize,
        box_slot: usize,
    ) -> Result<Option<Pk1Complete>> {
        self.get_mon_at(
            box_index
                .try_into()
                .or(Err(Error::BoxIndex(box_index as u8)))?,
            box_slot
                .try_into()
                .or(Err(Error::BoxSlot(box_index as u8)))?,
        )
    }

    #[wasm_bindgen(js_name = setMonAt)]
    pub fn set_mon_at_wasm(
        &mut self,
        box_index: u8,
        box_slot: u8,
        mon: Option<Pk1Complete>,
    ) -> Result<()> {
        match mon {
            Some(mon) => {
                self.try_replace_mon_at_checked(box_index, box_slot, mon)?;

                Ok(())
            }
            None => self.remove_mon_at_checked(box_index, box_slot),
        }
    }

    #[wasm_bindgen(js_name = fromBytes)]
    pub fn from_bytes_wasm(bytes: Box<[u8]>, game_idx: Option<u8>) -> Result<Self> {
        Self::from_bytes(&bytes, game_idx.and_then(OriginGame::try_from_u8))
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
        BOX_COUNT_JP_U8
    }

    #[wasm_bindgen(getter = BOX_ROWS)]
    pub fn box_rows_wasm() -> u8 {
        BOX_ROWS_JP
    }

    #[wasm_bindgen(getter = BOX_COLS)]
    pub fn box_cols_wasm() -> u8 {
        BOX_COLS_JP
    }

    #[wasm_bindgen(getter = SLOTS_PER_BOX)]
    pub fn box_size() -> u8 {
        BOX_SLOTS_JP_U8
    }

    #[wasm_bindgen(getter = currentPcBoxIdx)]
    pub fn current_pc_box_idx_wasm(&self) -> usize {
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

    #[wasm_bindgen(js_name = getBoxMonCount)]
    pub fn box_mon_count_wasm(&mut self, box_index: usize) -> std::result::Result<usize, JsError> {
        match BoxIndex::check_bound(box_index) {
            Ok(index) => Ok(self.box_mon_count(index)),
            Err(BoundViolated) => Err(BoundViolated.into()),
        }
    }

    #[wasm_bindgen(js_name = getPcMonCount)]
    pub fn pc_mon_count_wasm(&mut self) -> u16 {
        self.pc_mon_count() as u16
    }

    #[wasm_bindgen(js_name = convertOhpkm)]
    pub fn convert_ohpkm_wasm(
        &self,
        ohpkm: crate::ohpkm::OhpkmV2,
        strategy: Ts<crate::convert_strategy::ConvertStrategy>,
    ) -> Result<Pk1Complete> {
        self.convert_ohpkm(ohpkm, strategy.to_rust()?)
    }

    #[wasm_bindgen(getter = trainerName)]
    pub fn trainer_name_wasm(&self) -> String {
        self.trainer_name().to_string_lossy()
    }

    #[wasm_bindgen(js_name = getBoxName)]
    pub fn box_name_wasm(&mut self, box_index: usize) -> JsResult<String> {
        Ok(self.get_box_name(BoxIndex::check_bound(box_index)?))
    }

    #[wasm_bindgen(getter = gameOfOrigin)]
    pub fn origin_game_wasm(&self) -> OriginGame {
        self.game().unwrap_or(OriginGame::Red)
    }

    #[wasm_bindgen(setter = gameOfOrigin)]
    pub fn set_origin_game_wasm(&mut self, game: OriginGame) {
        self.game = Some(game);
    }

    #[wasm_bindgen(getter = language)]
    pub fn language_wasm(&self) -> Language {
        Language::Japanese
    }

    #[wasm_bindgen(js_name = prepareBytesForSaving)]
    pub fn prepare_bytes_for_saving_wasm(&mut self) -> Box<[u8]> {
        self.prepare_for_saving();
        self.get_bytes_copied().into_boxed_slice()
    }

    #[wasm_bindgen(js_name = getDisplayData)]
    pub fn display_data(&self) -> StdResult<js_sys::Object, JsValue> {
        let obj = js_sys::Object::new();
        add_string(&obj, "Current Box", self.current_box_index_raw())?;

        Ok(obj)
    }
}

fn add_string(
    obj: &js_sys::Object,
    key: impl Into<JsValue>,
    value: impl ToString,
) -> StdResult<bool, JsValue> {
    js_sys::Reflect::set(obj, &key.into(), &value.to_string().into())
}
