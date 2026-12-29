use super::{BOX_COLS, BOX_COUNT, BOX_ROWS, BOX_SLOTS, BoxIndex, BoxSlot, Pk7, Pk7Buffer};
use crate::encryption;
use crate::gen7_alola::gen7_alola_save_blocks::{
    Gen7BlockType as BlockType, MyStatus, ZerocopyBlock,
};
use crate::gen7_alola::gen7_items::{Gen7AlolaItemPouch, Gen7ItemData, Gen7ItemStorage};
use crate::items::ItemDataTs;
use crate::log;
use crate::result::{Error, Result};
use crate::traits::PkmBytes;

use pkm_rs_types::Language;
use pkm_rs_types::OriginGame;
use pkm_rs_types::read_u16_le;
use pkm_rs_types::strings::SizedUtf16String;
use pkm_rs_types::{BoundViolated, JsResult};

use serde::{Deserialize, Serialize};

use strum::IntoEnumIterator;
use tsify::{Ts, Tsify};
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
use crate::encryption::MemeCrypto;

const SM_SIZE_BYTES: usize = 0x6be00;
const USUM_SIZE_BYTES: usize = 0x6cc00;

const BOX_NAME_BYTE_LENGTH: usize = 0x22;

type BoxName = SizedUtf16String<BOX_NAME_BYTE_LENGTH>;

#[cfg(feature = "wasm")]
const USUM_BLOCK_CHECKSUMS_OFFSET: usize = USUM_SIZE_BYTES - 0x200 + 0x14;
#[cfg(feature = "wasm")]
const SM_BLOCK_CHECKSUMS_OFFSET: usize = SM_SIZE_BYTES - 0x200 + 0x14;

#[derive(tsify::Tsify, Serialize, Deserialize, Debug, Clone, Copy)]
pub enum SaveType {
    SunMoon,
    UltraSunMoon,
}

impl SaveType {
    const fn file_size_bytes(self) -> usize {
        match self {
            SaveType::SunMoon => SM_SIZE_BYTES,
            SaveType::UltraSunMoon => USUM_SIZE_BYTES,
        }
    }

    const fn mon_byte_offset(self, box_index: BoxIndex, box_slot: BoxSlot) -> usize {
        let pc_data_offset = BlockType::BoxPokemon.byte_span(self).offset();
        let box_offset =
            pc_data_offset + box_index.to_usize() * BOX_SLOTS as usize * (Pk7::BOX_SIZE);
        box_offset + box_slot.to_usize() * Pk7::BOX_SIZE
    }

    const fn pc_checksum_offset(self) -> usize {
        self.block_checksum_offset(BlockType::BoxPokemon)
    }

    const fn block_checksums_offset(self) -> usize {
        match self {
            SaveType::SunMoon => SM_BLOCK_CHECKSUMS_OFFSET,
            SaveType::UltraSunMoon => USUM_BLOCK_CHECKSUMS_OFFSET,
        }
    }

    const fn block_checksum_offset(self, block: BlockType) -> usize {
        self.block_checksums_offset() + (block as usize * 8) + 6
    }

    const fn meme_crypto(self) -> MemeCrypto {
        match self {
            SaveType::SunMoon => MemeCrypto::SunMoon,
            SaveType::UltraSunMoon => MemeCrypto::UltraSunUltraMoon,
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = Gen7AlolaSaveRust))]
#[derive(Serialize, Debug, Clone)]
pub struct Gen7AlolaSave {
    save_type: SaveType,
    #[serde(skip_serializing)]
    bytes: Box<[u8]>,
    size: usize,
}

impl Gen7AlolaSave {
    fn from_bytes_for_type(bytes: &[u8], save_type: SaveType) -> Result<Self> {
        if bytes.len() < save_type.file_size_bytes() {
            Err(Error::buffer_size_with_source(
                "gen 7 alola save file",
                save_type.file_size_bytes(),
                bytes.len(),
            ))
        } else {
            Ok(Self {
                save_type,
                bytes: bytes.into(),
                size: bytes.len(),
            })
        }
    }

    pub fn from_bytes_sunmoon(bytes: &[u8]) -> Result<Self> {
        Self::from_bytes_for_type(bytes, SaveType::SunMoon)
    }

    pub fn from_bytes_ultra(bytes: &[u8]) -> Result<Self> {
        Self::from_bytes_for_type(bytes, SaveType::UltraSunMoon)
    }

    #[cfg(feature = "wasm")]
    pub fn prepare_bytes_for_saving(&mut self) {
        self.refresh_block_checksum(BlockType::BoxPokemon);
        self.refresh_block_checksum(BlockType::MyItem);
        // for block in BlockType::iter() {
        //     self.refresh_block_checksum(block);
        // }
        self.refresh_save_checksum();
    }

    #[cfg(feature = "wasm")]
    pub fn refresh_block_checksum(&mut self, block: BlockType) {
        let checksum = self.calculate_block_checksum(block);
        self.set_block_checksum(block, checksum);
    }

    #[cfg(feature = "wasm")]
    pub fn set_block_checksum(&mut self, block: BlockType, checksum: u16) {
        let checksum_offset = self.save_type.block_checksum_offset(block);
        self.bytes[checksum_offset..checksum_offset + 2].copy_from_slice(&checksum.to_le_bytes());
    }

    #[cfg(test)]
    pub fn checksum_is_valid(&self) -> bool {
        self.save_type
            .meme_crypto()
            .stored_checksum_is_valid(&self.bytes)
    }

    #[cfg(test)]
    pub fn stored_save_checksum(&self) -> [u8; 32] {
        self.save_type.meme_crypto().stored_checksum(&self.bytes)
    }

    #[cfg(feature = "wasm")]
    pub fn refresh_save_checksum(&mut self) {
        self.save_type.meme_crypto().sign_in_place(&mut self.bytes);
    }

    fn calculate_block_checksum(&self, block: BlockType) -> u16 {
        let span = block.byte_span(self.save_type);
        encryption::crc16_ccitt_invert(&self.bytes, span.offset(), span.size())
    }

    fn get_trainer_data(&self) -> Result<MyStatus> {
        MyStatus::try_read(&self.bytes, self.save_type)
    }

    fn item_inventory(&self) -> impl Iterator<Item = Gen7ItemData> {
        let span = BlockType::MyItem.byte_span(self.save_type);
        let item_inventory_bytes = &self.bytes[span.range()];

        Gen7AlolaItemPouch::iter().flat_map(|pouch| {
            pouch
                .get_items(item_inventory_bytes, self.save_type)
                .collect::<Vec<_>>()
        })
    }

    pub fn update_item_inventory(&mut self, item_data: Gen7ItemData) -> Result<()> {
        let pouch = Gen7ItemStorage::pouch_for(item_data.item_id(), self.save_type)
            .ok_or(Error::other("unsupported item sent to Alola save"))?;
        pouch.set_item(&mut self.bytes, self.save_type, item_data)?;

        Ok(())
    }

    pub fn get_item_data(&mut self, item_id: u16) -> Option<Gen7ItemData> {
        let pouch = Gen7ItemStorage::pouch_for(item_id, self.save_type)?;
        pouch.get_item(&mut self.bytes, self.save_type, item_id)
    }

    fn copy_pokemon_bytes_to(&mut self, box_index: BoxIndex, box_slot: BoxSlot, data: &[u8]) {
        let byte_offset = self.save_type.mon_byte_offset(box_index, box_slot);
        self.bytes[byte_offset..byte_offset + Pk7::BOX_SIZE].copy_from_slice(data);
    }

    fn get_mon_bytes_raw(&self, box_index: BoxIndex, box_slot: BoxSlot) -> &[u8] {
        let byte_offset = self.save_type.mon_byte_offset(box_index, box_slot);
        &self.bytes[byte_offset..byte_offset + Pk7::BOX_SIZE]
    }

    fn get_mon_bytes_decrypted(&self, box_index: BoxIndex, box_slot: BoxSlot) -> Box<[u8]> {
        let mut copied_bytes = Box::from(self.get_mon_bytes_raw(box_index, box_slot));
        Pk7Buffer::box_span_mut(&mut copied_bytes).decrypt();

        copied_bytes
    }

    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        match bytes.len() {
            ..SM_SIZE_BYTES => Err(Error::buffer_size_with_source(
                "gen 7 alola save file",
                SM_SIZE_BYTES,
                bytes.len(),
            )),
            SM_SIZE_BYTES..USUM_SIZE_BYTES => Self::from_bytes_sunmoon(bytes),
            USUM_SIZE_BYTES.. => Self::from_bytes_ultra(bytes),
        }
    }

    fn get_mon_at(&self, box_index: BoxIndex, box_slot: BoxSlot) -> Result<Option<Pk7>> {
        let decrypted_bytes = self.get_mon_bytes_decrypted(box_index, box_slot);
        let national_dex = read_u16_le!(decrypted_bytes, 8);

        if national_dex > 0 {
            Pk7::from_bytes(&decrypted_bytes)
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
        mut mon: Option<Pk7>,
    ) -> Result<()> {
        let mon_bytes = if let Some(mon) = &mut mon {
            // checksum should always be up-to-date in the box data
            mon.refresh_checksum();
            mon.to_box_bytes_encrypted()
        } else {
            Pk7::empty_box_slot_bytes(&self.get_trainer_data()?.trainer_name)
        };

        // write bytes to box slot
        self.copy_pokemon_bytes_to(box_index, box_slot, &mon_bytes);

        // refresh pc checksum
        let checksum_offset = self.save_type.pc_checksum_offset();
        let calculated_checksum = self.calculate_block_checksum(BlockType::BoxPokemon);
        self.bytes[checksum_offset..checksum_offset + 2]
            .copy_from_slice(&calculated_checksum.to_le_bytes());

        Ok(())
    }

    fn box_name(&self, box_index: BoxIndex) -> BoxName {
        let start = BlockType::BoxNames.offset(self.save_type)
            + BOX_NAME_BYTE_LENGTH * box_index.get() as usize;
        let end = start + BOX_NAME_BYTE_LENGTH;
        let name_bytes: [u8; BOX_NAME_BYTE_LENGTH] = self.bytes[start..end]
            .try_into()
            .expect("end should be exactly BOX_NAME_BYTE_LENGTH after start");

        SizedUtf16String::from_bytes(name_bytes)
    }

    pub fn box_mon_count(&self, box_index: BoxIndex) -> usize {
        BoxSlot::all()
            .filter(|&box_slot| !Pk7::is_empty_slot(self.get_mon_bytes_raw(box_index, box_slot)))
            .count()
    }

    pub fn pc_mon_count(&self) -> usize {
        BoxIndex::all()
            .map(|box_index| self.box_mon_count(box_index))
            .sum()
    }

    fn convert_ohpkm(
        &self,
        ohpkm: crate::ohpkm::OhpkmV2,
        strategy: crate::convert_strategy::ConvertStrategy,
    ) -> Result<Pk7> {
        use crate::ohpkm::OhpkmConvert;
        Pk7::from_ohpkm(&ohpkm, strategy)
    }

    fn current_pc_box_idx(&self) -> usize {
        if self.bytes[0] >= 32 {
            0
        } else {
            self.bytes[0].into()
        }
    }

    const fn is_save(bytes: &[u8]) -> bool {
        bytes.len() == SM_SIZE_BYTES || bytes.len() == USUM_SIZE_BYTES
    }

    fn display_tid(&self) -> Result<String> {
        let trainer_data = self.get_trainer_data()?;
        Ok(crate::util::six_digit_trainer_id_from_parts(
            trainer_data.trainer_id.get(),
            trainer_data.secret_id.get(),
        ))
    }

    const fn includes_origin(origin: OriginGame) -> bool {
        matches!(
            origin,
            OriginGame::Sun | OriginGame::Moon | OriginGame::UltraSun | OriginGame::UltraMoon
        )
    }
}

#[cfg(feature = "wasm")]
#[cfg_attr(feature = "wasm", wasm_bindgen(js_class = Gen7AlolaSaveRust))]
#[allow(clippy::missing_const_for_fn)]
impl Gen7AlolaSave {
    #[wasm_bindgen(js_name = getMonAt)]
    pub fn get_mon_at_wasm(&self, box_index: u8, box_slot: u8) -> Result<Option<Pk7>> {
        self.get_mon_at(
            box_index.try_into().or(Err(Error::BoxIndex(box_index)))?,
            box_slot.try_into().or(Err(Error::BoxSlot(box_index)))?,
        )
    }

    #[wasm_bindgen(js_name = setMonAt)]
    pub fn set_mon_at_wasm(&mut self, box_index: u8, box_slot: u8, mon: Option<Pk7>) -> Result<()> {
        if let Ok(box_index) = box_index.try_into()
            && let Ok(box_slot) = box_slot.try_into()
        {
            self.set_mon_at(box_index, box_slot, mon)
        } else {
            Ok(())
        }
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

    #[wasm_bindgen(js_name = convertOhpkm)]
    pub fn convert_ohpkm_wasm(
        &self,
        ohpkm: crate::ohpkm::OhpkmV2,
        strategy: Ts<crate::convert_strategy::ConvertStrategy>,
    ) -> Result<Pk7> {
        self.convert_ohpkm(ohpkm, strategy.to_rust()?)
    }

    #[wasm_bindgen(js_name = fromBytes)]
    pub fn from_bytes_wasm(bytes: Box<[u8]>) -> Result<Self> {
        Self::from_bytes(&bytes)
    }

    #[wasm_bindgen]
    pub fn calc_pc_checksum_wasm(&self) -> u16 {
        self.calculate_block_checksum(BlockType::BoxPokemon)
    }

    #[wasm_bindgen(js_name = isValidSave)]
    pub fn is_valid_save_wasm(bytes: &[u8]) -> bool {
        Self::is_save(bytes)
    }

    #[wasm_bindgen(getter = displayId)]
    pub fn display_tid_wasm(&self) -> Result<String> {
        self.display_tid()
    }

    #[wasm_bindgen(getter = trainerName)]
    pub fn trainer_name_wasm(&self) -> Result<String> {
        Ok(self.get_trainer_data()?.trainer_name.to_string())
    }

    #[wasm_bindgen(getter = trainerId)]
    pub fn trainer_id_wasm(&self) -> Result<u16> {
        Ok(self.get_trainer_data()?.trainer_id.get())
    }

    #[wasm_bindgen(getter = secretId)]
    pub fn secret_id_wasm(&self) -> Result<u16> {
        Ok(self.get_trainer_data()?.secret_id.get())
    }

    #[wasm_bindgen(getter = trainerGender)]
    pub fn trainer_gender_wasm(&self) -> Result<u16> {
        Ok(self.get_trainer_data()?.gender_raw as u16)
    }

    #[wasm_bindgen(js_name = getBoxName)]
    pub fn box_name_wasm(&mut self, box_index: u8) -> std::result::Result<String, JsError> {
        match BoxIndex::check_bound(box_index) {
            Ok(index) => Ok(self.box_name(index).to_string()),
            Err(BoundViolated) => Err(BoundViolated.into()),
        }
    }

    #[wasm_bindgen(getter = MAX_BOX_COUNT)]
    pub fn max_box_count_wasm() -> u8 {
        BOX_COUNT
    }

    #[wasm_bindgen(getter = BOX_ROWS)]
    pub fn box_rows_wasm() -> u8 {
        BOX_ROWS
    }

    #[wasm_bindgen(getter = BOX_COLS)]
    pub fn box_cols_wasm() -> u8 {
        BOX_COLS
    }

    #[wasm_bindgen(getter = SLOTS_PER_BOX)]
    pub fn box_size() -> u8 {
        BOX_SLOTS
    }

    #[wasm_bindgen(getter = currentPcBoxIdx)]
    pub fn current_pc_box_idx_wasm(&self) -> usize {
        self.current_pc_box_idx()
    }

    #[wasm_bindgen(getter = gameOfOrigin)]
    pub fn game_of_origin_wasm(&self) -> Result<OriginGame> {
        Ok(OriginGame::from(self.get_trainer_data()?.game_raw))
    }

    #[wasm_bindgen(getter = language)]
    pub fn language_wasm(&self) -> Result<Language> {
        Ok(self.get_trainer_data()?.language)
    }

    #[wasm_bindgen(js_name = includesOrigin)]
    pub fn includes_origin_wasm(origin: OriginGame) -> bool {
        Self::includes_origin(origin)
    }

    #[wasm_bindgen(js_name = fileIsSave)]
    pub fn file_is_save_wasm(bytes: &[u8]) -> bool {
        Self::is_save(bytes)
    }

    #[wasm_bindgen(js_name = getItemInventory)]
    pub fn item_inventory_wasm(&self) -> Vec<Ts<ItemDataTs>> {
        self.item_inventory()
            .map(Gen7ItemData::into_ts)
            .filter_map(|item| item.into_ts().ok())
            .collect()
    }

    #[wasm_bindgen(js_name = updateItemData)]
    pub fn update_item_inventory_wasm(&mut self, v: Ts<ItemDataTs>) -> JsResult<()> {
        let item_data = v.to_rust()?;
        self.update_item_inventory(Gen7ItemData::from_ts(item_data))?;

        Ok(())
    }

    #[wasm_bindgen(js_name = prepareBytesForSaving)]
    pub fn prepare_bytes_for_saving_wasm(&self) -> Box<[u8]> {
        let mut cloned: Self = self.clone();
        cloned.prepare_bytes_for_saving();
        cloned.bytes
    }
}

#[cfg(feature = "wasm")]
#[cfg(test)]
mod tests {
    use std::path::Path;

    use pkm_rs_types::NationalDex;

    use crate::checksum::Checksum;
    use crate::convert_strategy::ConvertStrategy;
    use crate::gen7_alola::pk7_buffer::Pk7Buffer;
    use crate::ohpkm::{OhpkmConvert, OhpkmV2};
    use crate::result::Result;
    use crate::tests::{TestResult, pkm_from_file, save_bytes_from_file};

    use super::*;

    #[test]
    fn test_sm_encryption() -> std::result::Result<(), Box<dyn std::error::Error>> {
        use crate::checksum::{ChecksumAlgorithm, ChecksumU16Le};

        let moon_bytes = save_bytes_from_file(&Path::new("gen7-alola").join("moon"))?;
        let mut save = Gen7AlolaSave::from_bytes(&moon_bytes)?;
        assert_eq!(save.calc_pc_checksum_wasm(), 0xb28d);

        save.prepare_bytes_for_saving();
        assert_eq!(ChecksumU16Le::calc_over_bytes(&save.bytes), 0x3065);

        let reserialized = Gen7AlolaSave::from_bytes(&save.bytes)?;
        assert_eq!(reserialized.calc_pc_checksum_wasm(), 0xb28d);

        Ok(())
    }

    #[test]
    fn stored_checksum_is_valid() -> TestResult<()> {
        let moon_bytes = save_bytes_from_file(&Path::new("gen7-alola").join("moon"))?;
        let mut save = Gen7AlolaSave::from_bytes(&moon_bytes)?;
        assert!(save.checksum_is_valid());

        save.prepare_bytes_for_saving();
        assert!(save.checksum_is_valid());

        Ok(())
    }

    #[test]
    fn unchanged_file_keeps_checksum() -> TestResult<()> {
        let moon_bytes = save_bytes_from_file(&Path::new("gen7-alola").join("moon"))?;
        let mut save = Gen7AlolaSave::from_bytes(&moon_bytes)?;
        let initial_checksum = save.stored_save_checksum();

        save.prepare_bytes_for_saving();
        save.prepare_bytes_for_saving_wasm();
        assert!(save.stored_save_checksum() == initial_checksum);

        Ok(())
    }

    // this test checks for a previous bug caused by not padding the output of BigUint::to_bytes_be() in encryption::meme_crypto::rsa_private.
    // the bug would only occur roughly 1/256 times when encrypting with meme crypto, but was consistently recreatable by moving this scyther and then re-encrypting the save.
    #[test]
    fn sun_encryption_doesnt_fail_due_to_unpadded_rsa_private_output() -> TestResult<()> {
        let moon_bytes =
            save_bytes_from_file(&Path::new("gen7-alola").join("sun_breaks_if_no_rsa_padding"))?;
        let mut save = Gen7AlolaSave::from_bytes(&moon_bytes)?;

        let box_index = BoxIndex::check_bound(2).expect("should be valid");
        let box_slot = BoxSlot::check_bound(25).expect("should be valid");

        let scyther = save
            .get_mon_at(box_index, box_slot)
            .expect("slot (2, 25) should exist")
            .expect("slot (2, 25) is not empty");

        assert_eq!(scyther.species_and_form.0.get_ndex(), NationalDex::Scyther);

        save.set_mon_at(box_index, box_slot, None)?;
        save.prepare_bytes_for_saving();

        Ok(())
    }

    #[test]
    fn sm_save_calculate_checksum() -> Result<()> {
        let moon_bytes = save_bytes_from_file(&Path::new("gen7-alola").join("moon"))?;
        let save = Gen7AlolaSave::from_bytes(&moon_bytes)?;

        assert_eq!(save.calc_pc_checksum_wasm(), 0xb28d);
        Ok(())
    }

    #[test]
    fn usum_save_calculate_checksum() -> Result<()> {
        let moon_bytes = save_bytes_from_file(&Path::new("gen7-alola").join("ultrasun"))?;
        let save = Gen7AlolaSave::from_bytes(&moon_bytes)?;

        assert_eq!(save.calc_pc_checksum_wasm(), 0x4d97);
        Ok(())
    }

    #[test]
    fn pkm_checksum_calculation_is_correct() -> Result<()> {
        let moon_bytes = save_bytes_from_file(&Path::new("gen7-alola").join("moon"))?;
        let save = Gen7AlolaSave::from_bytes(&moon_bytes)?;

        for box_index in BoxIndex::all() {
            for slot in BoxSlot::all() {
                let mon_bytes = save.get_mon_bytes_decrypted(box_index, slot);
                let buffer = Pk7Buffer::box_span(&mon_bytes);
                if buffer.checksum() != buffer.calculate_checksum() {
                    return Err(Error::other(&format!(
                        "Invalid checksum for mon at box {box_index}, slot {slot}: expected {:#06x}, got {:#06x}",
                        buffer.calculate_checksum(),
                        buffer.checksum()
                    )));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn pokemon_is_same_before_after_setting_in_box() -> Result<()> {
        let moon_bytes = save_bytes_from_file(&Path::new("gen7-alola").join("moon"))?;
        let mut save = Gen7AlolaSave::from_bytes(&moon_bytes)?;

        let ribbon_master_ohpkm =
            pkm_from_file::<OhpkmV2>(&Path::new("ohpkm").join("ribbon-master.ohpkm"))?;

        let ribbon_master_pk7 =
            Pk7::from_ohpkm(&ribbon_master_ohpkm.0, ConvertStrategy::default())?;

        let box_index = BoxIndex::check_bound(0).expect("should be valid");
        let box_slot = BoxSlot::check_bound(9).expect("should be valid");

        save.set_mon_at(box_index, box_slot, Some(ribbon_master_pk7))?;
        let retrieved_ribbon_master = save
            .get_mon_at(box_index, box_slot)?
            .expect("ribbon master is present");

        if retrieved_ribbon_master.calculate_checksum() != ribbon_master_pk7.calculate_checksum() {
            return Err(Error::other(
                "pokemon changed between setting and retrieving",
            ));
        }

        Ok(())
    }

    const HONDEW_BERRY: u16 = 172;

    #[test]
    fn can_update_items_ultra_sun() -> Result<()> {
        let save_bytes = save_bytes_from_file(&Path::new("gen7-alola").join("ultrasun"))?;
        let mut save = Gen7AlolaSave::from_bytes(&save_bytes)?;

        save.update_item_inventory(
            Gen7ItemData::new()
                .with_item_id(HONDEW_BERRY)
                .with_count(12),
        )?;

        let hondew_berries = save
            .get_item_data(HONDEW_BERRY)
            .expect("Hondew Berries are present after being added to save");

        assert_eq!(
            hondew_berries.count(),
            12,
            "adding Hondew Berries to Ultra Sun save persists"
        );

        save.prepare_bytes_for_saving();

        let hondew_berries = save
            .get_item_data(HONDEW_BERRY)
            .expect("Hondew Berries are present after being added to save and saving");

        assert_eq!(
            hondew_berries.count(),
            12,
            "adding Hondew Berries to Ultra Sun save persists after saving"
        );

        Ok(())
    }
}
