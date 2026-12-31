use super::{BoxIndex, BOX_SIZE};
use super::BoxSlot;
use super::PK2PolishedCrystal;
use super::BOX_COLS;
use super::BOX_COUNT;
use super::BOX_ROWS;
use super::BOX_SLOTS;
use crate::result::{Error, Result};
use crate::traits::PkmBytes;
use arrayref::array_ref;
use pkm_rs_types::OriginGame;
use pkm_rs_types::BoundViolated;
use std::collections::HashMap;
use std::sync::LazyLock;


use serde::Serialize;

use crate::log;
use pkm_rs_types::strings::gameboy_byte_to_char_bi_mapping::convert_gameboy_byte_array_to_char_vec;
pub(crate) use crate::rom_hacks::polished_crystal::trainer_data::TrainerDataGen2PolishedCrystal;
use crate::rom_hacks::polished_crystal::trainer_data::{
  POLISHED_CRYSTAL_TRAINER_DATA_OFFSET, TRAINER_DATA_SIZE,
};
use crate::traits::OhpkmV2;
use tsify::Ts;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;
use pkm_rs_types::strings::polished_crystal_string::PolishedCrystalString;

const POLISHED_CRYSTAL_SIZE_BYTES: usize = 32_816;

const POLISHED_CRYSTAL_SAVE_VERSION_INFO_OFFSET: usize = 3_042;

const POLISHED_CRYSTAL_BOX_METADATA_OFFSET: usize = 13176;

const MON_FORM_INFO_OFFSET_BYTE_INDEX: usize = 21;

const POLISHED_CRYSTAL_LATEST_VERSION : u16 = 11u16;

const POLISHED_CRYSTAL_NUM_BOXES: u8 = 20;

const BOX_NAME_LENGTH: usize = 9;

const BOX_MON_DATA_SIZE: usize = 49;

const POLISHED_CRYSTAL_SAVE_VERSION_INFO_SIZE: usize = 2;

type BoxName = PolishedCrystalString<BOX_NAME_LENGTH>;







const MON_SPECIES_OFFSET_BYTE_INDEX: usize = 0;
#[cfg(feature = "wasm")]
const _POLISHED_CRYSTAL_PC_CHECKSUM_OFFSET: usize = 11533;

#[derive(Serialize, Debug, Copy, Clone)]
enum SaveType {
  PolishedCrystal,
}

static BOX_MON_SECTOR_ADDRESSES: LazyLock<HashMap<&str, usize>> = LazyLock::new(|| {
  HashMap::from([
    ("sBoxMons1A", 16384),
    ("sBoxMons1B", 0),
    ("sBoxMons1C", 13836),
    ("sBoxMons2A", 24576),
    ("sBoxMons2B", 3057),
    ("sBoxMons2C", 14424),
  ])
});

pub fn get_box_sector_address(sector_name: &str) -> Result<usize> {
  let map: HashMap<&str, usize> = BOX_MON_SECTOR_ADDRESSES.clone();

  if map.contains_key(sector_name) {
    Ok(map[sector_name])
  } else {
    Err(Error::other(&format!(
      "No mapping found for sector \"{}\"",
      sector_name
    )))
  }
}

#[cfg(feature = "wasm")]
impl SaveType {
  const fn file_size_bytes(&self) -> usize {
    match self {
      SaveType::PolishedCrystal => POLISHED_CRYSTAL_SIZE_BYTES,
    }
  }

  const fn trainer_data_offset(&self) -> usize {
    match self {
      SaveType::PolishedCrystal => POLISHED_CRYSTAL_TRAINER_DATA_OFFSET,
    }
  }

  /**
  Return the address of the metadata for the Pokémon at the given box and slot.
  */
  #[cfg(feature = "wasm")]
  const fn _get_box_byte_offset(&self, box_index: BoxIndex, box_slot: BoxSlot) -> usize {



    // todo!() Must perform a calculation to determine where to copy the Pokemon data.
    // This current value is inaccurate.
    POLISHED_CRYSTAL_BOX_METADATA_OFFSET
      + (box_slot.get() as usize * BOX_SIZE)
      + box_index.get() as usize
  }

  #[cfg(feature = "wasm")]
  const fn pc_checksum_offset(&self) -> usize {
    match self {
      SaveType::PolishedCrystal => _POLISHED_CRYSTAL_PC_CHECKSUM_OFFSET,
    }
  }


}

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = Gen2PolishedCrystalSaveRust))]
#[derive(Serialize, Debug, Clone)]
pub struct Gen2PolishedCrystalSave {
  save_type: SaveType,
  #[serde(skip_serializing)]
  bytes: Box<[u8]>,
  size: usize,
}

#[cfg(feature = "wasm")]
impl Gen2PolishedCrystalSave {
  fn from_bytes_for_type(bytes: &[u8], save_type: SaveType) -> Result<Self> {
    if bytes.len() < save_type.file_size_bytes() {
      Err(Error::buffer_size_with_source(
        "The loaded Gen 2 Pol\
        ished Crystal save file did not have the right expected size!",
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

  pub fn from_bytes_polished_crystal(bytes: &[u8]) -> Result<Self> {
    Self::from_bytes_for_type(bytes, SaveType::PolishedCrystal)
  }

  #[cfg(feature = "wasm")]
  pub fn prepare_bytes_for_saving(&self) -> Box<[u8]> {
    // let mut bytes = self.bytes.clone();

    todo!("Do checksum calcs");
    // let pc_checksum_offset = self.save_type.pc_checksum_offset();
    // bytes[pc_checksum_offset..pc_checksum_offset + 2]
    //   .copy_from_slice(&self.calc_checksum().to_le_bytes());

    // bytes
  }

  // fn calculate_pc_checksum(&self) -> u16 {
  //   encryption::crc16_ccitt_invert(&self.bytes, self.save_type.box_data_offset(), BOX_DATA_SIZE)
  // }

  fn get_trainer_data(&self) -> TrainerDataGen2PolishedCrystal {
    let offset = self.save_type.trainer_data_offset();
    let target_bytes = &self.bytes[offset..offset + TRAINER_DATA_SIZE]
      .try_into()
      .unwrap();
    TrainerDataGen2PolishedCrystal::from_bytes(target_bytes)
  }

  fn copy_pokemon_bytes_to(&mut self, box_index: BoxIndex, box_slot: BoxSlot, data: &[u8]) {
    let byte_offset : usize = Gen2PolishedCrystalSave::get_box_slot_address(self, box_index, box_slot);
    self.bytes[byte_offset..byte_offset + PK2PolishedCrystal::BOX_SIZE].copy_from_slice(data);

  }




  fn get_box_mon_bytes_raw(&self, _box_index: BoxIndex, _box_slot: BoxSlot) -> Option<[u8; 49]> {
    let bytes = self.bytes.clone();

    // Get information on the address of the Pokémon, by looking up the information from an index
    // in the save file.
    let metadata_byte = Self::get_metadata_address(_box_index, _box_slot, &bytes);

    if metadata_byte == 0 || metadata_byte - 1 == 0 {
      return None
    }

    let mon_metadata_index = metadata_byte - 1;

    let mon_flag = (bytes[POLISHED_CRYSTAL_BOX_METADATA_OFFSET
      + (33usize * _box_index.get() as usize)
      + 20usize
      + (_box_slot.get() / 8) as usize]
      >> (_box_slot.get() % 8))
      & 1;

    let mon_flag_number = if mon_flag == 0 { 1 } else { 2 };
    let mon_block_name = match mon_metadata_index {
      ..167 => 'A',
      167..195 => 'B',
      _ => 'C',
    };

    let sector_name = format!("sBoxMons{}{}", mon_flag_number, mon_block_name);
    let result = get_box_sector_address(&*sector_name);
    let mut address = result.unwrap();

    if mon_block_name == 'A' {
      address += (mon_metadata_index as usize) * 49usize;
    } else if mon_block_name == 'B' {
      address += (mon_metadata_index as usize - 167) * 49usize;
    } else {
      address += (mon_metadata_index as usize - 195) * 49usize;
    }

    let mon_address = address;
    let mon_bytes: [u8; BOX_MON_DATA_SIZE] = *array_ref!(bytes, mon_address, BOX_MON_DATA_SIZE);
    Some(mon_bytes)
  }

  fn get_metadata_address(_box_index: BoxIndex, _box_slot: BoxSlot, bytes: &Box<[u8]>) -> u8 {
    let byte_location = bytes[POLISHED_CRYSTAL_BOX_METADATA_OFFSET
      + ((33u16 * _box_index.get() as u16) + (_box_slot.get() as u16)) as usize];
    byte_location
  }

  pub(crate) fn from_bytes(bytes: &[u8]) -> Result<Self> {
    match bytes.len() {
      POLISHED_CRYSTAL_SIZE_BYTES => Self::from_bytes_polished_crystal(bytes),
      _ => Err(Error::buffer_size_with_source(
        "The loaded Gen 2 Polished Crystal save file did not have the right expected size!",
        POLISHED_CRYSTAL_SIZE_BYTES,
        bytes.len(),
      )),
    }
  }

  #[cfg(feature = "wasm")]
  pub(crate) fn get_mon_at(
    &self,
    box_index: BoxIndex,
    box_slot: BoxSlot,
  ) -> Result<Option<PK2PolishedCrystal>> {

    let mon_bytes_optional = self.get_box_mon_bytes_raw(box_index, box_slot);
    if !mon_bytes_optional.is_some() {
      return Ok(None)
    }

    let mon_bytes = mon_bytes_optional.unwrap();
    let national_dex = Self::get_polished_index(mon_bytes);

    if national_dex > 0 {
      PK2PolishedCrystal::from_bytes(&mon_bytes)
        .map(Some)
        .inspect_err(|err| log!("malformed pkm at box {box_index}, slot {box_slot}: {err}"))
    } else {
      Ok(None)
    }
  }

  fn get_polished_index(mon_bytes: [u8; 49]) -> u16 {
    mon_bytes[MON_SPECIES_OFFSET_BYTE_INDEX] as u16 |
      (((mon_bytes[MON_FORM_INFO_OFFSET_BYTE_INDEX] as u16) << 3) & 0x100u16)
  }


  fn set_mon_at(
    &mut self,
    box_index: BoxIndex,
    box_slot: BoxSlot,
    mut mon: Option<PK2PolishedCrystal>,
  ) {
    let mon_bytes = if let Some(mon) = &mut mon {
      mon.to_box_bytes_encrypted()
    } else {
      PK2PolishedCrystal::empty_box_slot_bytes(&self.get_trainer_data().trainer_name)
    };

    // write bytes to box slot
    self.copy_pokemon_bytes_to(box_index, box_slot, &mon_bytes);

  }

  fn box_name(&self, _box_index: BoxIndex) -> BoxName {
    let start_address = POLISHED_CRYSTAL_BOX_METADATA_OFFSET + (33usize * _box_index.get()
      as usize) + 23usize;

    let box_name_raw = array_ref!(self.bytes, start_address, 9);
    let vec = convert_gameboy_byte_array_to_char_vec(box_name_raw);
    let name_value = vec.join("");

    PolishedCrystalString::from(name_value.as_str())
  }



  pub fn box_mon_count(&self, box_index: BoxIndex) -> usize {
    BoxSlot::all()
      .filter(|&box_slot| {
        let bytes_option = self.get_box_mon_bytes_raw(box_index, box_slot);

        if bytes_option.is_none() {
          return false
        }

        let bytes = bytes_option.unwrap();
        !PK2PolishedCrystal::is_empty_slot(Some(bytes))
      })
      .count()
  }

  pub fn pc_mon_count(&self) -> usize {
    BoxIndex::all()
      .map(|box_index| self.box_mon_count(box_index))
      .sum()
  }

  fn convert_ohpkm(
    &self,
    ohpkm: OhpkmV2,
    strategy: crate::convert_strategy::ConvertStrategy,
  ) -> Result<PK2PolishedCrystal> {
    use crate::ohpkm::OhpkmConvert;
    PK2PolishedCrystal::from_ohpkm(&ohpkm, strategy)
  }

  fn current_pc_box_idx(&self) -> usize {
    if self.bytes[0] >= POLISHED_CRYSTAL_NUM_BOXES {
      0
    } else {
      self.bytes[0].into()
    }
  }

  /**
  Return true iff the provided bytes are a Polished Crystal save.
  */
  fn is_save(bytes: &[u8]) -> bool {
    if bytes.len() != POLISHED_CRYSTAL_SIZE_BYTES {
      return false;
    }

    let bytes1 = *array_ref![
            bytes,
            POLISHED_CRYSTAL_SAVE_VERSION_INFO_OFFSET,
            POLISHED_CRYSTAL_SAVE_VERSION_INFO_SIZE
        ];
    u16::from_be_bytes(bytes1) == POLISHED_CRYSTAL_LATEST_VERSION
  }

  const fn includes_origin(origin: OriginGame) -> bool {
    matches!(origin, OriginGame::PolishedCrystal)
  }

  fn get_box_slot_address(&self, _box_index: BoxIndex, _box_slot: BoxSlot) -> usize {
    todo!()
  }
}

#[cfg(feature = "wasm")]
#[cfg_attr(feature = "wasm", wasm_bindgen(js_class = Gen2PolishedCrystalSaveRust))]
#[allow(clippy::missing_const_for_fn)]
impl Gen2PolishedCrystalSave {
  #[wasm_bindgen(js_name = getMonAt)]
  pub fn get_mon_at_wasm(
    &self,
    box_index: u8,
    box_slot: u8,
  ) -> Result<Option<PK2PolishedCrystal>> {
    self.get_mon_at(
      box_index.try_into().or(Err(Error::BoxIndex(box_index)))?,
      box_slot.try_into().or(Err(Error::BoxSlot(box_index)))?,
    )
  }

  #[wasm_bindgen(js_name = setMonAt)]
  pub fn set_mon_at_wasm(
    &mut self,
    box_index: u8,
    box_slot: u8,
    mon: Option<PK2PolishedCrystal>,
  ) {
    if let Ok(box_index) = box_index.try_into()
      && let Ok(box_slot) = box_slot.try_into()
    {
      self.set_mon_at(box_index, box_slot, mon)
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
    ohpkm: OhpkmV2,
    strategy: Ts<crate::convert_strategy::ConvertStrategy>,
  ) -> Result<PK2PolishedCrystal> {
    self.convert_ohpkm(ohpkm, strategy.to_rust()?)
  }

  #[wasm_bindgen(js_name = fromBytes)]
  pub fn from_bytes_wasm(bytes: Box<[u8]>) -> Result<Self> {
    Self::from_bytes(&bytes)
  }

  // #[wasm_bindgen]
  // pub fn calc_checksum(&self) -> u16 {
  //   encryption::crc16_ccitt_invert(&self.bytes, self.save_type.box_data_offset(), BOX_DATA_SIZE)
  // }

  #[wasm_bindgen(js_name = isValidSave)]
  pub fn is_valid_save_wasm(bytes: &[u8]) {
    Self::is_save(bytes);
  }

  #[wasm_bindgen(getter = trainerName)]
  pub fn trainer_name_wasm(&self) -> String {
    self.get_trainer_data().trainer_name.to_string()
  }

  #[wasm_bindgen(getter = trainerId)]
  pub fn trainer_id_wasm(&self) -> u16 {
    self.get_trainer_data().trainer_id
  }

  #[wasm_bindgen(getter = trainerGender)]
  pub fn trainer_gender_wasm(&self) -> u16 {
    self.get_trainer_data().trainer_gender as u16
  }

  #[wasm_bindgen(getter = gameOfOrigin)]
  pub fn game_of_origin_wasm(&self) -> OriginGame {
    OriginGame::PolishedCrystal
  }

  #[wasm_bindgen(getter = secretId)]
  pub fn secret_id_wasm(&self) -> u16 {
    // Polished Crystal has no concept of a secret ID, so we return 0 as a placeholder.
    0u16
  }

  #[wasm_bindgen(getter = displayId)]
  pub fn display_tid_wasm(&self) -> String {
    // The older games do not have the concept of a display ID or a secret ID, so we just return the
    // trainer ID.
    self.trainer_id_wasm().to_string()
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


  #[wasm_bindgen(js_name = includesOrigin)]
  pub fn includes_origin_wasm(origin: OriginGame) -> bool {
    Self::includes_origin(origin)
  }

  #[wasm_bindgen(js_name = fileIsSave)]
  pub fn file_is_save_wasm(bytes: &[u8]) -> bool {
    Self::is_save(bytes)
  }

  #[wasm_bindgen(js_name = prepareBytesForSaving)]
  pub fn prepare_bytes_for_saving_wasm(&self) -> Box<[u8]> {
    self.prepare_bytes_for_saving()
  }
}

#[cfg(feature = "wasm")]
#[cfg(test)]
mod tests {
  use std::path::Path;
  use wasm_bindgen::convert::IntoWasmAbi;
  use wasm_bindgen_test::wasm_bindgen_test;
  use pkm_rs_resources::ball::Ball;
  use pkm_rs_resources::lookup::Lookup;
  use super::*;
  use crate::rom_hacks::polished_crystal::convert_to_polished_species_and_form;
  use pkm_rs_resources::polished_crystal::polished_pkm_form::PolishedPkmForm;
  use pkm_rs_resources::polished_crystal::polished_pkm_species::PolishedPkmSpecies;
  use pkm_rs_resources::polished_crystal::form::polished_form_index::PolishedFormIndex;
  use pkm_rs_resources::polished_crystal::form::polished_pkm_species_and_form::PolishedPkmSpeciesAndForm;
  use crate::traits::{HasSpeciesAndForm, IsShiny};
  use pkm_rs_types::polished_crystal_ivs::{PolishedCrystalIv, PolishedCrystalIvs};
  use pkm_rs_types::BinaryGender::Male;
  use pkm_rs_types::{AbilityNumber, Gender, Language, NationalDex};
  use pkm_rs_resources::polished_crystal::polished_to_global_dex_bimapping::POLISHED_TO_GLOBAL_DEX_BIMAPPING;
  use pkm_rs_types::Gender::Female;
  use pkm_rs_types::strings::SizedUtf16String;
  use crate::rom_hacks::polished_crystal::location::polished_location::PolishedLocation;
  use crate::tests::{save_bytes_from_file, TestResult};
  // todo!() A UI test case that verifies we can open up a save file, move a single mon within the
  // file, and then close and save it.


  pub fn mon_at(save: &Gen2PolishedCrystalSave, box_index: u8, box_slot: u8) -> Result<Option<PK2PolishedCrystal>> {
    save.get_mon_at(
      get_box_index(box_index)?, get_box_slot(box_slot)?)
  }

  #[test]
  fn can_access_all_pk2_polished_crystal_fields() -> std::result::Result<(), Box<dyn std::error::Error>> {

    let save = get_polished_crystal_save()?;
    assert_eq!(nat_dex_of_mon_at(&save, 0, 0)?.unwrap(), NationalDex::Heracross);

    let heracross = mon_at(&save, 0, 0)?.unwrap();

    assert_eq!(convert_to_polished_species_and_form(&heracross.species_and_form),
               PolishedPkmSpeciesAndForm::new(PolishedPkmSpecies::Heracross,
                                              PolishedFormIndex::from(1u8)));
    assert_eq!(heracross.ivs, PolishedCrystalIvs::new(
      PolishedCrystalIv::from(0),
      PolishedCrystalIv::from(2),
      PolishedCrystalIv::from(15),
      PolishedCrystalIv::from(15),
      PolishedCrystalIv::from(5),
      PolishedCrystalIv::from(10)
    ));

    assert_eq!(heracross.level_current, 12);
    assert_eq!(heracross.exp, 2160u32);
    assert_eq!(heracross.calculate_level(), 12);
    assert_eq!(heracross.ability_number, AbilityNumber::from(4));
    assert_eq!(heracross.gender, Gender::Male);

    assert_eq!(mon_at(&save, 11, 1)?.unwrap().gender, Female);

    Ok(())
  }

  #[test]
  fn can_access_caught_location()-> std::result::Result<(), Box<dyn std::error::Error>> {
    let save = get_polished_crystal_save()?;
    let location_caught = mon_at(&save, 0, 1)?.unwrap().location_index_caught;

    assert_eq!(PolishedLocation::from(location_caught),  PolishedLocation::IlexForest);
    assert_eq!(pkm_rs_resources::pkhex_text::location_name(OriginGame::PolishedCrystal,
                       Language::English, location_caught as usize), Some("Ilex Forest"));

    Ok(())
  }

  #[test]
  fn shininess_renders() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let save = get_polished_crystal_save()?;

    assert!(mon_at(&save, 11, 0)?.unwrap().is_shiny());
    assert!(!mon_at(&save, 11, 1)?.unwrap().is_shiny());

    Ok(())
  }

  #[test]
  fn box_name_of_max_len_is_valid() -> std::result::Result<(), Box<dyn std::error::Error>> {

    let save = get_polished_crystal_save()?;
    let box_name_raw = get_box_name(save, 18)?;
    assert_eq!(box_name_raw, String::from("123456789"));

    Ok(())
}

  #[test]
  fn items_render_properly() -> std::result::Result<(), Box<dyn std::error::Error>> {

    let save = get_polished_crystal_save()?;
    const LUCKY_EGG_ID : u16 = 231;

    assert_eq!(mon_at(&save, 18, 4)?.unwrap().held_item_index, LUCKY_EGG_ID);

    Ok(())
  }

  #[test]
  fn ohpkm_preserves_data() -> TestResult<()> {
    let save = get_polished_crystal_save()?;
    let heracross = mon_at(&save, 0, 0)?.unwrap();
    let converted_mon = OhpkmV2::convert_without_backup(&heracross);


    assert_eq!(converted_mon.ability_num(), AbilityNumber::from(4));
    assert_eq!(String::from(&converted_mon.nickname().resize::<26>()).trim(),
               String::from(&heracross.nickname).trim_matches('\0'));
    assert_eq!(converted_mon.nature(), heracross.nature);
    assert_eq!(converted_mon.ball(), Ball::Poke);

    Ok(())
  }

  #[test]
  fn convert_between_polished_and_national_string_types() -> TestResult<()> {
    let polished_string = PolishedCrystalString::<10>::from("Heracross");
    let utf16_string = polished_string.to_sized_utf16_string::<20>();
    let raw_string = String::from(&utf16_string);
    assert_eq!(String::from("Heracross"), raw_string);

    Ok(())
  }

  #[test]
  fn trainer_data_is_valid() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let save = get_polished_crystal_save()?;

    let trainer_data = save.get_trainer_data();

    assert_eq!(String::from(&trainer_data.trainer_name), "Richard");
    assert_eq!(trainer_data.trainer_id, 23239);
    assert_eq!(trainer_data.trainer_gender, Male);

    Ok(())
  }

  #[test]
  fn box_name_with_6_chars_is_valid() -> std::result::Result<(), Box<dyn std::error::Error>> {

    let save = get_polished_crystal_save()?;
    let box_name_raw = get_box_name(save, 2)?;
    assert_eq!(box_name_raw, String::from("Dragon"));

    Ok(())
  }

  fn get_box_name(save: Gen2PolishedCrystalSave, index: u8) -> Result<String> {
    let box_name: BoxName = save.box_name(BoxIndex::check_bound(index).unwrap());
    let box_name_raw = String::from(&box_name);
    Ok(box_name_raw)
  }

  #[test]
  fn item_data_is_valid() -> std::result::Result<(), Box<dyn std::error::Error>> {

    let save = get_polished_crystal_save()?;

    let heracross = mon_at(&save, 0, 0)?.unwrap();
    assert_eq!(heracross.held_item_index, 0);

    Ok(())
  }

  #[test]
  fn retrieving_pkm_wasm_info_is_valid() -> std::result::Result<(), Box<dyn std::error::Error>> {

    let save = get_polished_crystal_save()?;

    let heracross = mon_at(&save, 0, 0)?.unwrap();
    heracross.get_bytes_wasm();

    Ok(())
  }

  // #[test]
  // fn valid_regional_forms()-> std::result::Result<(), Box<dyn std::error::Error>> {
  //
  //   // todo!() Test whether all regional forms render properly.
  //
  //   Ok(())
  // }

  #[test]
  fn mon_with_dex_greater_than_255_renders_properly() -> std::result::Result<(), Box<dyn std::error::Error>> {

    let save = get_polished_crystal_save()?;

    assert_eq!(nat_dex_of_mon_at(&save, 7, 4)?.unwrap(), NationalDex::Mantyke);
    Ok(())
  }

  #[test]
  fn valid_box_data() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let save = get_polished_crystal_save()?;

    assert_eq!(nat_dex_of_mon_at(&save, 0, 0)?.unwrap(), NationalDex::Heracross);
    assert_eq!(form_dex_of_mon_at(&save, 0, 0)?.unwrap(), PolishedPkmForm::Heracross);
    assert_eq!(nat_dex_of_mon_at(&save, 0, 1)?.unwrap(), NationalDex::Beedrill);
    assert_eq!(nat_dex_of_mon_at(&save, 0, 2)?.unwrap(), NationalDex::Butterfree);
    assert_eq!(nat_dex_of_mon_at(&save, 0, 3)?.unwrap(), NationalDex::Pinsir);
    assert_eq!(nat_dex_of_mon_at(&save, 0, 4)?.unwrap(), NationalDex::Ledyba);
    assert_eq!(nat_dex_of_mon_at(&save, 0, 5)?.unwrap(), NationalDex::Spinarak);
    assert_eq!(nat_dex_of_mon_at(&save, 0, 6)?.unwrap(), NationalDex::Venonat);


    assert_eq!(nat_dex_of_mon_at(&save, 3, 0)?.unwrap(), NationalDex::Pichu);
    assert_eq!(nat_dex_of_mon_at(&save, 3, 1)?.unwrap(), NationalDex::Pichu);
    assert_eq!(nat_dex_of_mon_at(&save, 3, 2)?.unwrap(), NationalDex::Chinchou);
    assert_eq!(nat_dex_of_mon_at(&save, 3, 3)?.unwrap(), NationalDex::Elekid);
    assert_eq!(nat_dex_of_mon_at(&save, 1, 0)?.unwrap(), NationalDex::Meowth);
    assert_eq!(nat_dex_of_mon_at(&save, 1, 1)?.unwrap(), NationalDex::Murkrow);

    for i in 0..20 {
      for j in 0..20 {
        let mon = mon_at(&save, i, j)?;


        if mon.is_none() {
          continue;
        }

        let target_mon = mon.unwrap();
        target_mon.species_and_form.get_form_metadata();
        target_mon.species_and_form.get_species_metadata();
        target_mon.species_and_form.get_ndex();
      }
    }

    Ok(())
  }

  pub fn get_polished_crystal_save() -> Result<Gen2PolishedCrystalSave> {
    let bytes = save_bytes_from_file(&Path::new("gen2-polished-crystal").join("standard.sav"));

    let save: Gen2PolishedCrystalSave = Gen2PolishedCrystalSave::from_bytes(&*bytes?)?;
    Ok(save)
  }

  pub fn form_dex_of_mon_at(save: &Gen2PolishedCrystalSave, box_index: u8, box_slot: u8) -> Result<Option<PolishedPkmForm>> {
    let option = mon_at(save, box_index, box_slot)?;

    if option.is_none() {
      return Ok(None)
    }

    Ok(Some(form_dex_at(option)))
  }

  pub fn form_dex_at(pkm: Option<PK2PolishedCrystal>) -> PolishedPkmForm {
    convert_to_polished_species_and_form(&pkm.unwrap().species_and_form).form
  }

  pub fn nat_dex_of_mon_at(save: &Gen2PolishedCrystalSave, box_index: u8, box_slot: u8) -> Result<Option<NationalDex>> {
    let option = mon_at(save, box_index, box_slot)?;

    if option.is_none() {
      return Ok(None)
    }

    Ok(Some(nat_dex_at(option)))
  }

  pub fn nat_dex_at(target_mon: Option<PK2PolishedCrystal>) -> NationalDex {
    *(POLISHED_TO_GLOBAL_DEX_BIMAPPING.get_by_left(&convert_to_polished_species_and_form(
      &target_mon.unwrap().species_and_form).species).unwrap())
  }



  pub fn get_box_slot(slot_index: u8) -> Result<BoxSlot> {
    slot_index.try_into().or(Err(Error::BoxSlot(slot_index)))
  }

  pub fn get_box_index(ind: u8) -> Result<BoxIndex> {
    ind.try_into().or(Err(Error::BoxIndex(ind)))
  }



}

