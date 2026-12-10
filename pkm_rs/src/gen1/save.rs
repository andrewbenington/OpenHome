use super::{
    BOX_COLS_INTL, BOX_COUNT_INTL, BOX_ROWS_INTL, BOX_SLOTS_INTL, BoxIndexIntl, BoxSlotIntl,
    PK1_SIZE_BOX_INTL,
};
use crate::gen1::STRING_LENGTH_INTL;
use crate::gen1::pk1_buffer::{Pk1IntlBoxBuffer, Pk1IntlFile};
use crate::result::{Error, Result};
use crate::strings::Gen1StringIntl;
use crate::util;

use arrayref::array_ref;
use pkm_rs_types::BinaryGender;
use pkm_rs_types::OriginGame;
use pkm_rs_types::read_u16_le;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;
use zerocopy::transmute_ref;

const SAVE_SIZE_BYTES: usize = 0x8000;
const BOX_DATA_SIZE_INTL: usize =
    (((11 * 2) + PK1_SIZE_BOX_INTL + 1) * BOX_SLOTS_INTL as usize) + 2; // 0x462

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u32)]
enum IntlOffsets {
    //DexCaught = 0x25A3,
    //DexSeen = 0x25B6,
    Items = 0x25C9,
    Money = 0x25F3,
    //Rival = 0x25F6,
    //Options = 0x2601,
    //Badges = 0x2602,
    TID16 = 0x2605,
    PikaFriendship = 0x271C,
    //PikaBeachScore = 0x2741,
    //PrinterBrightness = 0x2744,
    PCItems = 0x27E6,
    CurrentBoxIndex = 0x284C,
    //HallOfFameCount = 0x284E,
    //Coin = 0x2850,
    //ObjectSpawnFlags = 0x2852,
    //EventWork = 0x289C,
    Starter = 0x29C3,
    //EventFlag = 0x29F3,
    //PlayTime = 0x2CED,
    //Daycare = 0x2CF4,
    //Party = 0x2F2C,
    CurrentBox = 0x30C0,
    Checksum = 0x3523,
}

const STORED_PKM_SIZE_INTL: usize = 69;

const OT_OFFSET: usize = 0x2598;

const SIZE_BOX_LIST: usize =
    ((STRING_LENGTH_INTL * 2) + PK1_SIZE_BOX_INTL + 1) * (BOX_COUNT_INTL as usize) + 2;

const BOX_COUNT_HALVED: u8 = BOX_COUNT_INTL / 2;
#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = Gen1SaveIntlRust))]
#[derive(Debug)]
pub struct Gen1SaveIntl(Vec<u8>);

impl Gen1SaveIntl {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let byte_length = bytes.len();

        if byte_length != SAVE_SIZE_BYTES {
            return Err(Error::buffer_size_with_source(
                "gen 1 save file",
                SAVE_SIZE_BYTES,
                byte_length,
            ));
        }

        Ok(Self(bytes.to_vec()))
    }

    fn current_box_index(&self) -> u8 {
        self.0[IntlOffsets::CurrentBoxIndex as usize] & 0x7F
    }

    fn get_raw_current_box(&self) -> &[u8; BOX_DATA_SIZE_INTL] {
        array_ref![
            &self.0,
            IntlOffsets::CurrentBox as usize,
            BOX_DATA_SIZE_INTL
        ]
    }

    fn get_raw_box_data(&self, index: BoxIndexIntl) -> &[u8; BOX_DATA_SIZE_INTL] {
        let offset = Self::get_box_data_offset(index);
        array_ref![self.0, offset, BOX_DATA_SIZE_INTL]
    }

    fn get_box_data_offset(index: BoxIndexIntl) -> usize {
        if index < BOX_COUNT_HALVED {
            Self::box_offset_first_half(index)
        } else {
            Self::box_offset_second_half(index)
        }
    }

    fn box_offset_first_half(index: BoxIndexIntl) -> usize {
        0x4000 + (index * BOX_DATA_SIZE_INTL)
    }

    const fn box_offset_second_half(index: BoxIndexIntl) -> usize {
        0x6000 + ((index.get() - BOX_COUNT_HALVED) as usize * BOX_DATA_SIZE_INTL)
    }

    fn current_box_is_flushed(&self) -> bool {
        (self.0[IntlOffsets::CurrentBoxIndex as usize] & 0x80) != 0
    }

    fn get_box(&self, box_index: BoxIndexIntl) -> Gen1BoxIntl {
        Gen1BoxIntl {
            bytes: if box_index.get() == self.current_box_index() {
                self.get_raw_current_box()
            } else {
                self.get_raw_box_data(box_index)
            }
            .to_vec(),
        }
    }

    pub fn trainer_id(&self) -> u16 {
        read_u16_le!(self.0, IntlOffsets::TID16 as usize)
    }

    pub const fn trainer_gender(&self) -> BinaryGender {
        BinaryGender::Male
    }

    pub fn is_yellow(&self) -> bool {
        let starter = self.0[IntlOffsets::Starter as usize];
        if starter != 0 {
            return starter == 0x54; // Pikachu
        }
        self.0[IntlOffsets::PikaFriendship as usize] != 0 // initial Pikachu friendship is nonzero
    }

    fn current_pc_box_idx(&self) -> usize {
        if self.0[IntlOffsets::CurrentBoxIndex as usize] >= super::BOX_COUNT_INTL {
            0
        } else {
            self.0[IntlOffsets::CurrentBoxIndex as usize].into()
        }
    }

    const fn is_save(bytes: &[u8]) -> bool {
        bytes.len() == SAVE_SIZE_BYTES
    }

    fn display_tid(&self) -> String {
        util::five_digit_trainer_id_padded(self.trainer_id())
    }

    const fn includes_origin(origin: OriginGame) -> bool {
        matches!(
            origin,
            OriginGame::Red | OriginGame::BlueGreen | OriginGame::Yellow
        )
    }
}

#[cfg(feature = "wasm")]
#[cfg_attr(feature = "wasm", wasm_bindgen(js_class = Gen1SaveIntlRust))]
#[allow(clippy::missing_const_for_fn)]
impl Gen1SaveIntl {
    #[wasm_bindgen(js_name = fromBytes)]
    pub fn from_bytes_wasm(bytes: Box<[u8]>) -> Result<Self> {
        Self::from_bytes(&bytes)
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
    pub fn current_pc_box_idx_wasm(&self) -> usize {
        self.current_pc_box_idx()
    }

    #[wasm_bindgen(getter = isYellow)]
    pub fn is_yellow_wasm(&self) -> bool {
        self.is_yellow()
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

#[derive(Clone)]
pub struct Gen1BoxIntl {
    pub bytes: Vec<u8>,
}
const BOX_PKM_DATA_OFFSET: usize = 0x16;
const BOX_TRAINER_NAME_OFFSET: usize = 0x2aa;
const BOX_NICKNAME_OFFSET: usize = 0x386;

impl Gen1BoxIntl {
    fn get_mon_bytes_raw(&self, box_slot: BoxSlotIntl) -> &[u8; PK1_SIZE_BOX_INTL] {
        let byte_offset = BOX_PKM_DATA_OFFSET + (box_slot.to_usize()) * PK1_SIZE_BOX_INTL;
        array_ref![self.bytes, byte_offset, PK1_SIZE_BOX_INTL]
    }

    fn pkm_buffer(&self, box_slot: BoxSlotIntl) -> &Pk1IntlBoxBuffer {
        transmute_ref!(self.get_mon_bytes_raw(box_slot))
    }

    fn trainer_name(&self, box_slot: BoxSlotIntl) -> Gen1StringIntl {
        let byte_offset = BOX_TRAINER_NAME_OFFSET + (box_slot.to_usize()) * STRING_LENGTH_INTL;
        Gen1StringIntl::from_bytes(array_ref![self.bytes, byte_offset, STRING_LENGTH_INTL])
    }

    fn nickname(&self, box_slot: BoxSlotIntl) -> Gen1StringIntl {
        let byte_offset = BOX_NICKNAME_OFFSET + (box_slot.to_usize()) * STRING_LENGTH_INTL;
        Gen1StringIntl::from_bytes(array_ref![self.bytes, byte_offset, STRING_LENGTH_INTL])
    }

    fn get_pk1_at(&self, box_slot: BoxSlotIntl) -> Pk1IntlFile {
        let box_data: Pk1IntlBoxBuffer = *transmute_ref!(self.get_mon_bytes_raw(box_slot));
        let trainer_name = self.trainer_name(box_slot);
        let nickname = self.nickname(box_slot);
        Pk1IntlFile::assemble(box_data, trainer_name, nickname)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::LazyLock;

    use pkm_rs_resources::lookup;
    use pkm_rs_types::Language;

    use super::*;
    use crate::gen1::Pk1Intl;
    use crate::tests;
    use crate::tests::TestResult;

    static BLUE_SAVE: LazyLock<Gen1SaveIntl> = LazyLock::new(|| {
        let path = Path::new("gen1").join("blue.sav");
        let bytes = tests::save_bytes_from_file(&path).expect("blue.sav exists");
        Gen1SaveIntl::from_bytes(&bytes).expect("blue.sav loads successfully")
    });

    #[test]
    fn all_mons() -> TestResult<()> {
        for box_index in BoxIndexIntl::all() {
            let pc_box = BLUE_SAVE.get_box(box_index);
            for box_slot in BoxSlotIntl::all() {
                let buffer = pc_box.pkm_buffer(box_slot);
                let Ok(mon) = Pk1Intl::try_from(buffer) else {
                    continue;
                };
                let Ok(ndex) = mon.species_index.into_ndex() else {
                    continue;
                };

                println!(
                    "box {box_index}, slot {box_slot}: {}",
                    lookup::species_name(ndex, Language::English)
                );
                println!("{:#?}", mon);
            }
        }

        Ok(())
    }

    #[test]
    fn all_mons_with_strings() -> TestResult<()> {
        for box_index in BoxIndexIntl::all() {
            let pc_box = BLUE_SAVE.get_box(box_index);
            for box_slot in BoxSlotIntl::all() {
                let mon = pc_box.get_pk1_at(box_slot);
                let Ok(ndex) = mon.box_data.species_index.into_ndex() else {
                    continue;
                };

                println!(
                    "box {box_index}, slot {box_slot}: {}",
                    lookup::species_name(ndex, Language::English)
                );
                println!("{:#?}", mon);
            }
        }

        Ok(())
    }
}
