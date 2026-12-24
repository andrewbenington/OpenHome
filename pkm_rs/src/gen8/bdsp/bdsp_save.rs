use super::bdsp_save_blocks::BdspBlockType as BlockType;
use super::{BOX_COLS, BOX_NAME_LENGTH, BOX_ROWS, BOX_SLOTS, BoxIndex, BoxSlot, MAX_BOX_COUNT};
use crate::checksum::RefreshChecksum;
use crate::gen8::BoxName;
use crate::gen8::bdsp::Pb8;
use crate::gen8::bdsp::bdsp_save_blocks::{Config, MyStatus, ZerocopyBlock};
use crate::gen8::pk8_pb8_buffer::Pk8Pb8Buffer;
use crate::log;
use crate::result::{Error, Result, StdResult};
use crate::traits::PkmBytes;

use md5::Digest;
use pkm_rs_types::{BinaryGender, BoundViolated, Language, TsResult, read_u16_le};
use pkm_rs_types::{OriginGame, strings::SizedUtf16String};
use serde::Serialize;

#[cfg(feature = "wasm")]
use pkm_rs_types::TryIntoTs;
use tsify::Ts;
#[cfg(feature = "wasm")]
use tsify::Tsify;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

const SAVE_SIZE_BYTES_V1_0: usize = 0xE9828;
pub const SAVE_SIZE_BYTES_V1_1: usize = 0xEDC20;
const SAVE_SIZE_BYTES_V1_2: usize = 0xEED8C;
pub const SAVE_SIZE_BYTES_V1_3: usize = 0xEF0A4;

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = BdspSaveRust))]
#[derive(Serialize, Debug, Clone)]
pub struct BdspSave {
    save_version: BdspVersion,
    #[serde(skip_serializing)]
    bytes: Box<[u8]>,
    byte_length: usize,
}

impl BdspSave {
    const CHECKSUM_OFFSET: usize = SAVE_SIZE_BYTES_V1_0 - 16;

    pub fn from_bytes(bytes: Box<[u8]>) -> Result<Self> {
        let byte_length = bytes.len();

        if byte_length < SAVE_SIZE_BYTES_V1_0 {
            return Err(Error::buffer_size_with_source(
                "bdsp save file min",
                SAVE_SIZE_BYTES_V1_0,
                byte_length,
            ));
        } else if byte_length > SAVE_SIZE_BYTES_V1_3 {
            return Err(Error::buffer_size_with_source(
                "bdsp save file max",
                SAVE_SIZE_BYTES_V1_3,
                byte_length,
            ));
        }

        Ok(Self {
            save_version: BdspVersion::detect(&bytes)?,
            bytes,
            byte_length,
        })
    }

    #[cfg(test)]
    pub fn checksum_is_valid(&self) -> bool {
        let checksum = self.stored_save_checksum();
        let digest: [u8; 16] = md5::compute(self.save_with_zero_checksum()).into();

        checksum == digest
    }

    #[cfg(test)]
    pub fn stored_save_checksum(&self) -> [u8; 16] {
        let mut checksum = [0u8; 16];
        checksum.copy_from_slice(&self.bytes[Self::CHECKSUM_OFFSET..Self::CHECKSUM_OFFSET + 16]);

        checksum
    }

    fn save_with_zero_checksum(&self) -> Box<[u8]> {
        let mut bytes_copy = self.bytes.clone();
        bytes_copy[Self::CHECKSUM_OFFSET..Self::CHECKSUM_OFFSET + 16].copy_from_slice(&[0u8; 16]);

        bytes_copy
    }

    fn calculate_save_checksum(&self) -> Digest {
        let bytes_copy = self.save_with_zero_checksum();
        md5::compute(bytes_copy)
    }

    #[cfg(feature = "wasm")]
    pub fn refresh_save_checksum(&mut self) {
        let digest: [u8; 16] = self.calculate_save_checksum().into();

        self.bytes[Self::CHECKSUM_OFFSET..Self::CHECKSUM_OFFSET + 16].copy_from_slice(&digest);
    }

    pub fn box_mon_count(&self, box_index: BoxIndex) -> usize {
        BoxSlot::all()
            .filter(|&box_slot| !Pb8::is_empty_slot(&self.get_mon_bytes_raw(box_index, box_slot)))
            .count()
    }

    pub fn pc_mon_count(&self) -> usize {
        BoxIndex::all()
            .map(|box_index| self.box_mon_count(box_index))
            .sum()
    }

    const fn mon_byte_offset(&self, box_index: BoxIndex, box_slot: BoxSlot) -> usize {
        let box_offset = BlockType::BoxContents.offset()
            + box_index.to_usize() * BOX_SLOTS as usize * (Pb8::BOX_SIZE);
        box_offset + box_slot.to_usize() * Pb8::BOX_SIZE
    }

    fn copy_pokemon_bytes_to(&mut self, box_index: BoxIndex, box_slot: BoxSlot, data: &[u8]) {
        let byte_offset = self.mon_byte_offset(box_index, box_slot);
        self.bytes[byte_offset..byte_offset + Pb8::BOX_SIZE].copy_from_slice(data);
    }

    fn get_mon_bytes_decrypted(&self, box_index: BoxIndex, box_slot: BoxSlot) -> Box<[u8]> {
        let mut pokemon_bytes = self.get_mon_bytes_raw(box_index, box_slot);
        Pk8Pb8Buffer::new_mut(&mut pokemon_bytes).decrypt();

        pokemon_bytes
    }

    fn get_mon_bytes_raw(&self, box_index: BoxIndex, box_slot: BoxSlot) -> Box<[u8]> {
        let byte_offset = self.mon_byte_offset(box_index, box_slot);
        Box::from(&self.bytes[byte_offset..byte_offset + Pb8::BOX_SIZE])
    }

    fn get_mon_at(&self, box_index: BoxIndex, box_slot: BoxSlot) -> Result<Option<Pb8>> {
        let decrypted_bytes = self.get_mon_bytes_decrypted(box_index, box_slot);
        let national_dex = Pk8Pb8Buffer::new(&decrypted_bytes).species_ndex();

        if national_dex > 0 {
            Pb8::from_bytes(&decrypted_bytes)
                .map(Some)
                .inspect_err(|err| log!("malformed pkm at box {box_index}, slot {box_slot}: {err}"))
        } else {
            Ok(None)
        }
    }

    fn set_mon_at(
        &mut self,
        box_index: BoxIndex,
        box_slot: BoxSlot,
        mut mon: Option<Pb8>,
    ) -> Result<()> {
        let mon_bytes = if let Some(mon) = &mut mon {
            // stored stats and checksum should always be up-to-date in the box data
            mon.recalculate_stats();
            mon.refresh_checksum();

            mon.to_box_bytes_encrypted()
        } else {
            Self::empty_box_slot_bytes()
        };

        // write bytes to box slot
        self.copy_pokemon_bytes_to(box_index, box_slot, &mon_bytes);

        Ok(())
    }

    pub fn empty_box_slot_bytes() -> Box<[u8]> {
        // ANY CHANGES TO THIS MUST BE TESTED IN A BDSP SAVE FILE
        // ensure moving a Pokémon from a save slot in OpenHome such that
        // its previous slot is made empty does not result in a Bad Egg
        // being left in the slot
        let mut bytes = Box::new([0u8; Pb8::BOX_SIZE]);
        let mut buffer = Pk8Pb8Buffer::new_mut(bytes.as_mut_slice());

        buffer.refresh_checksum();
        buffer.encrypt();

        bytes
    }

    fn my_status(&self) -> Result<MyStatus> {
        MyStatus::try_read(&self.bytes)
    }

    fn config_data(&self) -> Result<Config> {
        Config::try_read(&self.bytes)
    }

    #[cfg(feature = "wasm")]
    pub fn prepare_bytes_for_saving(&mut self) {
        self.refresh_save_checksum();
    }

    fn convert_ohpkm(
        &self,
        ohpkm: crate::ohpkm::OhpkmV2,
        strategy: crate::convert_strategy::ConvertStrategy,
    ) -> Result<Pb8> {
        use crate::ohpkm::OhpkmConvert;
        Pb8::from_ohpkm(&ohpkm, strategy)
    }

    fn box_name(&self, box_index: BoxIndex) -> BoxName {
        let start = BlockType::BoxLayout.offset() + BOX_NAME_LENGTH * box_index.get() as usize;
        let end = start + BOX_NAME_LENGTH;
        let name_bytes: [u8; BOX_NAME_LENGTH] = self.bytes[start..end]
            .try_into()
            .expect("end should be exactly BOX_NAME_LENGTH after start");

        SizedUtf16String::from_bytes(name_bytes)
    }

    // https://github.com/kwsch/PKHeX/blob/26.12.02/PKHeX.Core/Saves/Substructures/Gen8/BS/BoxLayout8b.cs#L128
    fn current_pc_box_idx(&self) -> usize {
        let offset = BlockType::BoxLayout.offset() + 0x61E;
        if self.bytes[offset] >= MAX_BOX_COUNT {
            0
        } else {
            self.bytes[offset].into()
        }
    }
    fn set_current_pc_box_idx(&mut self, value: u8) {
        if value < MAX_BOX_COUNT {
            let offset = BlockType::BoxLayout.offset() + 0x61E;
            self.bytes[offset] = value;
        }
    }

    const fn is_save(bytes: &[u8]) -> bool {
        if bytes.len() < SAVE_SIZE_BYTES_V1_0 && bytes.len() > SAVE_SIZE_BYTES_V1_3 {
            return false;
        }

        // avoid Luminescent Platinum saves
        let lumi_version = read_u16_le!(bytes, 0);
        !matches!(lumi_version, 0 | 0x103 | 0x134)
    }

    fn display_tid(&self) -> Result<String> {
        let trainer_data = self.my_status()?;
        Ok(crate::util::six_digit_trainer_id_from_parts(
            trainer_data.trainer_id.get(),
            trainer_data.secret_id.get(),
        ))
    }

    fn rival_name(&self) -> SizedUtf16String<26> {
        let offset: usize = 0x55F4;
        SizedUtf16String::from_bytes(self.bytes[offset..offset + 0x1A].try_into().unwrap())
    }

    fn game_of_origin(&self) -> Result<OriginGame> {
        let game_raw = self.my_status()?.game_raw;
        match game_raw != 0 {
            false => Ok(OriginGame::BrilliantDiamond),
            true => Ok(OriginGame::ShiningPearl),
        }
    }

    const fn includes_origin(origin: OriginGame) -> bool {
        origin.is_bdsp()
    }
}

//fn display_u16_hex(value: impl Into<u16>) -> String {
//    format!("0x{:04x}", value.into())
//}

//fn add_field(
//    obj: &js_sys::Object,
//    key: impl Into<JsValue>,
//    value: impl Into<JsValue>,
//) -> StdResult<bool, JsValue> {
//    js_sys::Reflect::set(obj, &key.into(), &value.into())
//}

fn add_string(
    obj: &js_sys::Object,
    key: impl Into<JsValue>,
    value: impl ToString,
) -> StdResult<bool, JsValue> {
    js_sys::Reflect::set(obj, &key.into(), &value.to_string().into())
}

//fn add_u16_hex(
//    obj: &js_sys::Object,
//    key: impl Into<JsValue>,
//    value: impl Into<u16>,
//) -> StdResult<bool, JsValue> {
//    js_sys::Reflect::set(obj, &key.into(), &display_u16_hex(value).into())
//}

#[cfg(feature = "wasm")]
#[cfg_attr(feature = "wasm", wasm_bindgen(js_class = BdspSaveRust))]
#[allow(clippy::missing_const_for_fn)]
impl BdspSave {
    #[wasm_bindgen(js_name = getMonAt)]
    pub fn get_mon_at_wasm(&self, box_index: u8, box_slot: u8) -> Result<Option<Pb8>> {
        self.get_mon_at(
            box_index.try_into().or(Err(Error::BoxIndex(box_index)))?,
            box_slot.try_into().or(Err(Error::BoxSlot(box_index)))?,
        )
    }

    #[wasm_bindgen(js_name = setMonAt)]
    pub fn set_mon_at_wasm(&mut self, box_index: u8, box_slot: u8, mon: Option<Pb8>) -> Result<()> {
        if let Ok(box_index) = box_index.try_into()
            && let Ok(box_slot) = box_slot.try_into()
        {
            self.set_mon_at(box_index, box_slot, mon)
        } else {
            Ok(())
        }
    }

    #[wasm_bindgen(js_name = convertOhpkm)]
    pub fn convert_ohpkm_wasm(
        &self,
        ohpkm: crate::ohpkm::OhpkmV2,
        strategy: Ts<crate::convert_strategy::ConvertStrategy>,
    ) -> Result<Pb8> {
        self.convert_ohpkm(ohpkm, strategy.to_rust()?)
    }

    #[wasm_bindgen(js_name = fromBytes)]
    pub fn from_bytes_wasm(bytes: Box<[u8]>) -> Result<Self> {
        Self::from_bytes(bytes)
    }

    #[wasm_bindgen(js_name = isValidSave)]
    pub fn is_valid_save_wasm(bytes: &[u8]) -> bool {
        Self::is_save(bytes)
    }

    #[wasm_bindgen(getter = displayId)]
    pub fn display_tid_wasm(&self) -> String {
        self.display_tid().unwrap_or("000000".to_owned())
    }

    #[wasm_bindgen(getter = trainerName)]
    pub fn trainer_name_wasm(&self) -> String {
        self.my_status().unwrap().trainer_name.to_string()
    }

    #[wasm_bindgen(getter = trainerId)]
    pub fn trainer_id_wasm(&self) -> u16 {
        self.my_status().unwrap().trainer_id.get()
    }

    #[wasm_bindgen(getter = secretId)]
    pub fn secret_id_wasm(&self) -> u16 {
        self.my_status().unwrap().secret_id.get()
    }

    #[wasm_bindgen(getter = trainerGender)]
    pub fn trainer_gender_wasm(&self) -> BinaryGender {
        match self.my_status().unwrap().gender_raw == 1 {
            true => BinaryGender::Male,
            false => BinaryGender::Female,
        }
    }

    #[wasm_bindgen(js_name = getBoxName)]
    pub fn box_name_wasm(&mut self, box_index: u8) -> std::result::Result<String, JsError> {
        match BoxIndex::check_bound(box_index) {
            Ok(index) => Ok(self.box_name(index).to_string()),
            Err(BoundViolated) => Err(BoundViolated.into()),
        }
    }

    #[wasm_bindgen(getter = MAX_BOX_COUNT)]
    pub fn max_box_count() -> u8 {
        MAX_BOX_COUNT
    }

    #[wasm_bindgen(getter = BOX_ROWS)]
    pub fn box_rows() -> u8 {
        BOX_ROWS
    }

    #[wasm_bindgen(getter = BOX_COLS)]
    pub fn box_cols() -> u8 {
        BOX_COLS
    }

    #[wasm_bindgen(getter = SLOTS_PER_BOX)]
    pub fn box_size() -> u8 {
        BOX_COLS * BOX_ROWS
    }

    #[wasm_bindgen(getter = currentPcBoxIdx)]
    pub fn current_pc_box_idx_wasm(&self) -> usize {
        self.current_pc_box_idx()
    }

    #[wasm_bindgen(setter = currentPcBoxIdx)]
    pub fn set_current_pc_box_idx_wasm(&mut self, value: u8) {
        self.set_current_pc_box_idx(value)
    }

    #[wasm_bindgen(js_name = getBoxMonCount)]
    pub fn box_mon_count_wasm(&mut self, box_index: u8) -> std::result::Result<usize, JsError> {
        match BoxIndex::check_bound(box_index) {
            Ok(index) => Ok(self.box_mon_count(index)),
            Err(BoundViolated) => Err(BoundViolated.into()),
        }
    }

    #[wasm_bindgen(js_name = getPcMonCount)]
    pub fn pc_mon_count_wasm(&mut self) -> usize {
        self.pc_mon_count()
    }

    #[wasm_bindgen(getter = gameOfOrigin)]
    pub fn game_of_origin_wasm(&self) -> OriginGame {
        self.game_of_origin().unwrap_or_default()
    }

    #[wasm_bindgen(getter = language)]
    pub fn language_wasm(&self) -> Language {
        Language::try_from(self.config_data().unwrap().language.get() as u8).unwrap_or_default()
    }

    //#[wasm_bindgen(js_name = getPokedexOwned)]
    //pub fn pokedex_owned_wasm(&self) -> Result<u16> {
    //    match self.blocks.trainer_card.fields() {
    //        Ok(fields) => Ok(fields.pokedex_owned.get()),
    //        Err(err) => Err(Error::Other(format!("error reading pokedex_owned: {err}"))),
    //    }
    //}

    #[wasm_bindgen(js_name = getDisplayData)]
    pub fn display_data(&self) -> StdResult<js_sys::Object, JsValue> {
        let obj = js_sys::Object::new();
        //let trainer_data = self.my_status().unwrap();

        // TODO: Pokédex Entries Registered
        add_string(&obj, "Rival Name", self.rival_name())?;
        add_string(&obj, "Save Version", self.save_version.to_string())?;
        add_string(
            &obj,
            "Calculated Checksum",
            format!("{:x}", self.calculate_save_checksum()),
        )?;

        Ok(obj)
    }

    #[wasm_bindgen(getter = saveVersion)]
    pub fn save_version_wasm(&self) -> TsResult<BdspVersion> {
        self.save_version.try_into_ts()
    }

    #[wasm_bindgen(js_name = includesOrigin)]
    pub fn includes_origin_wasm(origin: OriginGame) -> bool {
        Self::includes_origin(origin)
    }

    #[wasm_bindgen(js_name = fileIsSave)]
    pub fn file_is_save_wasm(bytes: &[u8]) -> bool {
        Self::is_save(bytes)
    }

    //#[wasm_bindgen(js_name = getItemInventory)]
    //pub fn item_inventory_wasm(&self) -> Vec<Ts<ItemDataTs>> {}

    //#[wasm_bindgen(js_name = "updateItemData")]
    //pub fn update_item_inventory_wasm(&mut self, v: Ts<ItemDataTs>) -> JsResult<()> {}

    #[wasm_bindgen(js_name = prepareBytesForSaving)]
    pub fn prepare_bytes_for_saving_wasm(&self) -> Box<[u8]> {
        let mut cloned: Self = self.clone();
        cloned.prepare_bytes_for_saving();
        cloned.bytes
    }
}

#[derive(Clone, Copy, Debug, strum::Display)]
#[cfg_attr(feature = "wasm", derive(Tsify, serde::Serialize, serde::Deserialize))]
pub enum BdspVersion {
    Vanilla(VanillaVersion),
    LumiPlat(LumiPlatVersion),
}

impl BdspVersion {
    fn detect(bytes: &[u8]) -> Result<Self> {
        let len = bytes.len();
        match (read_u16_le!(bytes, 0), len) {
            (0x2c, SAVE_SIZE_BYTES_V1_1) => Ok(Self::LumiPlat(LumiPlatVersion::V1_1)),
            (0x34, SAVE_SIZE_BYTES_V1_3) => Ok(Self::LumiPlat(LumiPlatVersion::V1_3)),
            (0x0134, SAVE_SIZE_BYTES_V1_3) => Ok(Self::LumiPlat(LumiPlatVersion::V1_3rv1)),
            _ => match (bytes[0], len) {
                (0x25, SAVE_SIZE_BYTES_V1_0) => Ok(Self::Vanilla(VanillaVersion::V1)),
                (0x2c, SAVE_SIZE_BYTES_V1_1) => Ok(Self::Vanilla(VanillaVersion::V1_1)),
                (0x32, SAVE_SIZE_BYTES_V1_2) => Ok(Self::Vanilla(VanillaVersion::V1_2)),
                (0x34, SAVE_SIZE_BYTES_V1_3) => Ok(Self::Vanilla(VanillaVersion::V1_3)),
                _ => Err(Error::Other(
                    "BDSP save has invalid version identifier".to_owned(),
                )),
            },
        }
    }
}

#[cfg_attr(feature = "wasm", derive(Tsify, serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, strum::Display)]
pub enum VanillaVersion {
    #[strum(to_string = "Version 1.0.0")]
    V1,
    #[strum(to_string = "Version 1.1.0")]
    V1_1,
    #[strum(to_string = "Version 1.2.0")]
    V1_2,
    #[strum(to_string = "Version 1.3.0")]
    V1_3,
}

#[cfg_attr(feature = "wasm", derive(Tsify, serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, strum::Display)]
pub enum LumiPlatVersion {
    #[strum(to_string = "Version 1.1.0-Luminescent")]
    V1_1,
    #[strum(to_string = "Version 1.3.0-Luminescent")]
    V1_3,
    #[strum(to_string = "Version 1.3.0-Luminescent (Revision 1)")]
    V1_3rv1,
}

// TODO: tests
